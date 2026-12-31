// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native owner-facing curation routes.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use axum::{
    Extension, Json, Router,
    body::Bytes,
    extract::{FromRef, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use jiff::civil::Date;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{response_locale, strings, text},
};
use solstone_core_entity::{
    EncoderIdentity, EntityMergeError, EntityMergeOptions, EntityReviewCandidateError,
    EntityStoreError, EntityWriteError, LockError, MalformedPolicy, accept_merge_candidate,
    commit_entity_merge, dismiss_merge_candidate, load_merge_candidates, preview_entity_merge,
    read_ambiguities, read_entity_identity, read_identity_map, standing_merge_for_suggestion,
};
use solstone_core_facets::{
    FacetNames, facet_name_key, list_declared_facet_names, read_facet_declaration,
};
use solstone_core_speaker_resolve::{
    candidate_tracker::CandidateTracker, speaker_candidate_pair_review_candidates as pair_store,
    speaker_review_candidates as speaker_store,
};

use crate::{Clock, assets, http};

mod copy;

const ENTITY_BUSY: &str = "journal.window.facets.curation.response.entity.busy.detail";
const SPEAKER_BUSY: &str = "journal.window.facets.curation.response.speaker.busy.detail";

#[derive(Clone)]
struct Curation {
    root: PathBuf,
    clock: Clock,
}

impl FromRef<Curation> for PathBuf {
    fn from_ref(curation: &Curation) -> Self {
        curation.root.clone()
    }
}

impl FromRef<Curation> for Clock {
    fn from_ref(curation: &Curation) -> Self {
        curation.clock.clone()
    }
}

pub fn routes(root: PathBuf, clock: Clock) -> Router {
    Router::new()
        .route("/app/curation/", get(|| async { assets::shell() }))
        .route(
            "/app/curation/workspace",
            get(|| async { assets::curation_workspace() }),
        )
        .route(
            "/app/curation/static/curation_evidence.js",
            get(|| async { assets::curation_evidence_js() }),
        )
        .route(
            "/app/curation/static/agent_suggestions.js",
            get(|| async { assets::curation_agent_suggestions_js() }),
        )
        .route("/app/curation/api/state", get(state))
        .route("/app/curation/api/summary", get(summary))
        .route("/app/curation/api/entity/preview", post(entity_preview))
        .route("/app/curation/api/entity/accept", post(entity_accept))
        .route("/app/curation/api/entity/dismiss", post(entity_dismiss))
        .route(
            "/app/curation/api/entity/accept-batch",
            post(entity_accept_batch),
        )
        .route(
            "/app/curation/api/entity/dismiss-batch",
            post(entity_dismiss_batch),
        )
        .route("/app/curation/api/speaker/preview", post(speaker_preview))
        .route("/app/curation/api/speaker/accept", post(speaker_accept))
        .route("/app/curation/api/speaker/dismiss", post(speaker_dismiss))
        .route(
            "/app/curation/api/speaker-candidate-pair/accept",
            post(pair_accept),
        )
        .route(
            "/app/curation/api/speaker-candidate-pair/dismiss",
            post(pair_dismiss),
        )
        .with_state(Curation { root, clock })
}

/// Upper bound on one page, so a caller cannot ask for the unpaged state by
/// passing a huge limit.
const STATE_PAGE_MAX: usize = 200;

/// The lists a curation page pages through, keyed as the page names its groups.
/// Facet and speaker-name suggestions stay whole: they are few, and the page
/// merges facet rows by name before it renders them.
const PAGED_LISTS: [(&str, &str); 4] = [
    ("entity", "entity_items"),
    ("ambiguity", "ambiguity_groups"),
    ("set_aside", "set_aside_items"),
    ("pair", "speaker_candidate_pair_items"),
];

#[derive(Debug, Default, Deserialize)]
struct StateQuery {
    limit: Option<usize>,
    group: Option<String>,
    offset: Option<usize>,
    #[serde(default)]
    owner_view: bool,
}

async fn state(
    State(root): State<PathBuf>,
    State(clock): State<Clock>,
    Query(query): Query<StateQuery>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    if let Some(response) = corrupt_config(&root) {
        return response;
    }
    let value = match load_state(&root, clock.now().date(), locale, &query) {
        Ok(value) => value,
        Err(error) => {
            return http::error(
                "entity_operation_failed",
                "journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be",
                error.into(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    match query.group.as_deref() {
        None => {
            let mut value = value;
            strip_missing_pair_audio_in_state(&root, &mut value);
            Json(value).into_response()
        }
        Some("pair") => {
            let mut page = value;
            strip_missing_pair_audio_in_page(&root, &mut page);
            Json(page).into_response()
        }
        Some(group) => match group_page(value, group, query.offset.unwrap_or(0), query.limit) {
            Some(mut page) => {
                if group == "ambiguity" && query.owner_view {
                    prepare_candidates(&root, &mut page["items"]);
                }
                Json(page).into_response()
            }
            None => http::error(
                "unknown_group",
                "journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation",
                http::Detail::with_arg(
                    "journal.window.facets.curation.response.detail.unknown.group",
                    "group",
                    group.to_owned(),
                ),
                StatusCode::BAD_REQUEST,
            ),
        },
    }
}

/// Installed only when the journal serves suggestions from agents.
#[derive(Clone, Copy)]
pub struct AgentReviewCount(pub fn(&Path) -> Option<usize>);

pub fn review_total(root: &Path, today: Date, agents: Option<AgentReviewCount>) -> Option<usize> {
    let pending = match agents {
        Some(read) => read.0(root)?,
        None => 0,
    };
    Some(to_review_count(root, today) + pending)
}

async fn summary(
    State(root): State<PathBuf>,
    State(clock): State<Clock>,
    agents: Option<Extension<AgentReviewCount>>,
) -> Response {
    if let Some(response) = corrupt_config(&root) {
        return response;
    }
    // The count alone: building the whole review state to count it read every
    // speaker pair's recordings.
    let agents = agents.map(|Extension(read)| read);
    match tokio::task::spawn_blocking(move || review_total(&root, clock.now().date(), agents)).await
    {
        Ok(to_review) => Json(json!({ "to_review": to_review })).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[cfg(test)]
fn suggestions_to_review(state: &Value) -> usize {
    let mut facet_groups = std::collections::BTreeSet::new();
    if let Some(items) = state.get("facet_items").and_then(Value::as_array) {
        for item in items {
            let name = item.get("name").and_then(Value::as_str).unwrap_or_default();
            facet_groups.insert(facet_name_key(name));
        }
    }
    let ambiguity_count = state
        .get("ambiguity_groups")
        .and_then(Value::as_array)
        .map(|arr| arr.len())
        .unwrap_or(0);
    let speaker_count = state
        .get("speaker_items")
        .and_then(Value::as_array)
        .map(|arr| arr.len())
        .unwrap_or(0);
    let pair_count = state
        .get("speaker_candidate_pair_items")
        .and_then(Value::as_array)
        .map(|arr| arr.len())
        .unwrap_or(0);

    facet_groups.len() + ambiguity_count + speaker_count + pair_count
}

/// Fast read-only count of open suggestions to review for shell badges,
/// skipping entity-merge candidate loading and display copy hydration. `today`
/// is the owner's own day.
pub fn to_review_count(root: &Path, today: Date) -> usize {
    let existing_facets = FacetNames::read(root).unwrap_or_default();
    let mut facet_groups = std::collections::BTreeSet::new();
    if let Ok(rows) = solstone_core_facets::load_listed_candidates(root, today) {
        for row in rows {
            if row.get("status").and_then(Value::as_str) != Some("open") {
                continue;
            }
            let key = string(&row, "name_key");
            let name = string_or(&row, "name", &key);
            if existing_facets.facet(&name).is_some() {
                continue;
            }
            facet_groups.insert(facet_name_key(&name));
        }
    }
    let mut ambiguity_groups = std::collections::BTreeSet::new();
    if let Ok(rows) = read_ambiguities(root, MalformedPolicy::Raise) {
        for row in rows {
            let status = row.get("status").and_then(Value::as_str).unwrap_or("open");
            if status != "open" || is_row_suppressed(&row) {
                continue;
            }
            let mut candidate_ids: Vec<String> = row
                .get("ranked_candidates")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|c| c.get("id").and_then(Value::as_str).map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            candidate_ids.sort();
            candidate_ids.dedup();
            if !candidate_ids.is_empty() {
                ambiguity_groups.insert(candidate_ids);
            }
        }
    }
    let speaker_count = visible_speakers(
        root,
        speaker_store::load_candidates(root).unwrap_or_default(),
    )
    .count();
    let pair_count = pair_store::count_open_candidates(root).unwrap_or(0);

    facet_groups.len() + ambiguity_groups.len() + speaker_count + pair_count
}

fn page_limit(limit: Option<usize>) -> usize {
    limit.unwrap_or(STATE_PAGE_MAX).clamp(1, STATE_PAGE_MAX)
}

/// One page of a list, plus how many the whole list holds. Entity rows page by
/// suggested pair, because the page shows one suggestion per pair and gathers
/// that pair's facets from every row it has; a pair is never split across pages.
fn page_of(list: &str, items: &[Value], offset: usize, limit: usize) -> (Vec<Value>, usize) {
    if list != "entity_items" {
        let page = items.iter().skip(offset).take(limit).cloned().collect();
        return (page, items.len());
    }
    let pair = |item: &Value| {
        (
            item.get("source_slug")
                .map(Value::to_string)
                .unwrap_or_default(),
            item.get("target_slug")
                .map(Value::to_string)
                .unwrap_or_default(),
        )
    };
    let mut order = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for item in items {
        let key = pair(item);
        if seen.insert(key.clone()) {
            order.push(key);
        }
    }
    let total = order.len();
    let chosen: std::collections::HashSet<_> = order.into_iter().skip(offset).take(limit).collect();
    let page = items
        .iter()
        .filter(|item| chosen.contains(&pair(item)))
        .cloned()
        .collect();
    (page, total)
}

/// The state with every paged list cut to its first page, and each list's full
/// size under `totals`. `ambiguity_items` is left out: the page reads the groups.
fn first_pages(mut state: Value, limit: Option<usize>) -> Value {
    let limit = page_limit(limit);
    let mut totals = Map::new();
    if let Some(object) = state.as_object_mut() {
        for (group, list) in PAGED_LISTS {
            let items = object
                .get(list)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let (page, total) = page_of(list, &items, 0, limit);
            object.insert(list.to_owned(), Value::Array(page));
            totals.insert(group.to_owned(), json!(total));
        }
        object.insert("ambiguity_items".to_owned(), json!([]));
        object.insert("totals".to_owned(), Value::Object(totals));
        object.insert("limit".to_owned(), json!(limit));
    }
    state
}

fn group_page(state: Value, group: &str, offset: usize, limit: Option<usize>) -> Option<Value> {
    let (_, list) = PAGED_LISTS.iter().find(|(name, _)| *name == group)?;
    let items = state
        .get(*list)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let (page, total) = page_of(list, &items, offset, page_limit(limit));
    Some(json!({"group": group, "items": page, "total": total, "offset": offset}))
}

fn is_row_suppressed(row: &Value) -> bool {
    row.get("review")
        .and_then(Value::as_object)
        .and_then(|r| r.get("suppression"))
        .is_some_and(|s| !s.is_null())
}

/// Whether an entity slug resolves to a live, non-hidden entity in the journal.
///
/// Matches the Entities tidy-up duplicate list and Home's possible-duplicates
/// count so deleted, merged, missing, or hidden entities never surface as open
/// merge suggestions.
pub(crate) fn entity_slug_is_live_and_shown(
    root: &Path,
    identity_map: &solstone_core_entity::EntityIdentityMap,
    slug: &str,
) -> bool {
    let Some(winner_dir) = identity_map.resolved.get(slug) else {
        return false;
    };
    let Ok(Some(identity)) = read_entity_identity(root, winner_dir) else {
        return true;
    };
    !solstone_core_entity::entity_is_hidden(identity.value())
}

/// Shared live-entity filter for open entity merge candidates in curation
/// state and review counts.
pub(crate) fn open_entity_merge_row_is_live(
    root: &Path,
    identity_map: &solstone_core_entity::EntityIdentityMap,
    row: &Value,
) -> bool {
    let source_slug = row
        .get("source_slug")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let target_slug = row
        .get("target_slug")
        .and_then(Value::as_str)
        .unwrap_or_default();
    entity_slug_is_live_and_shown(root, identity_map, source_slug)
        && entity_slug_is_live_and_shown(root, identity_map, target_slug)
        && !identity_map.is_person_and_place(root, source_slug, target_slug)
}

fn load_state(root: &Path, today: Date, locale: &str, query: &StateQuery) -> Result<Value, String> {
    if query.group.as_deref() == Some("pair") {
        let offset = query.offset.unwrap_or(0);
        let (items, total) = pair_page(root, offset, page_limit(query.limit), query.owner_view)?;
        return Ok(json!({"group":"pair", "items":items, "total":total,"offset":offset}));
    }
    let owner_view = query.owner_view;
    let existing_facets = FacetNames::read(root).unwrap_or_default();
    let facet_items = solstone_core_facets::load_listed_candidates(root, today)
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter(|row| row.get("status").and_then(Value::as_str) == Some("open"))
        .filter(|row| {
            let key = string(row, "name_key");
            let name = string_or(row, "name", &key);
            existing_facets.facet(&name).is_none()
        })
        .map(facet_item)
        .collect::<Vec<_>>();
    let mut entity_items = Vec::new();
    let mut set_aside_items = Vec::new();
    let candidates = if owner_view {
        solstone_core_entity::load_merge_candidates_for_display(root, None, None, locale)
    } else {
        load_merge_candidates(root, None, None)
    }
    .map_err(|error| error.to_string())?;
    let mut identity_map: Option<solstone_core_entity::EntityIdentityMap> = None;
    for row in candidates {
        match solstone_core_entity::entity_merge_open_class(&row) {
            solstone_core_entity::EntityMergeOpenClass::SuppressedOpen => {
                set_aside_items.push(set_aside_merge_item(row));
            }
            solstone_core_entity::EntityMergeOpenClass::Open => {
                // The curation UI does not render open entity merges (they live
                // in Entities); skip per-row disk liveness checks in owner_view.
                if owner_view {
                    continue;
                }
                let map = match identity_map.as_ref() {
                    Some(map) => map,
                    None => {
                        let loaded = read_identity_map(root).map_err(|error| error.to_string())?;
                        identity_map.insert(loaded)
                    }
                };
                if open_entity_merge_row_is_live(root, map, &row) {
                    entity_items.push(entity_item(row));
                }
            }
            solstone_core_entity::EntityMergeOpenClass::Other => {}
        }
    }
    let mut ambiguity_items = Vec::new();
    let mut ambiguity_group_rows: std::collections::BTreeMap<Vec<String>, Vec<Map<String, Value>>> =
        std::collections::BTreeMap::new();
    let mut ambiguity_group_candidates: std::collections::BTreeMap<Vec<String>, Vec<Value>> =
        std::collections::BTreeMap::new();

    for row in read_ambiguities(root, MalformedPolicy::Raise).map_err(|error| error.to_string())? {
        let status = row.get("status").and_then(Value::as_str).unwrap_or("open");
        if (is_row_suppressed(&row) && status == "open")
            || (status == "resolved"
                && row.pointer("/review/choice/kind").and_then(Value::as_str) == Some("automatic"))
        {
            set_aside_items.push(set_aside_ambiguity_item(row));
        } else if status == "open" {
            ambiguity_items.push(ambiguity_item(row.clone()));
            if let Some(obj) = row.as_object() {
                let mut candidate_ids: Vec<String> = obj
                    .get("ranked_candidates")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|c| c.get("id").and_then(Value::as_str).map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                candidate_ids.sort();
                candidate_ids.dedup();
                if !candidate_ids.is_empty() {
                    let candidates = obj
                        .get("ranked_candidates")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    ambiguity_group_candidates
                        .entry(candidate_ids.clone())
                        .or_insert(candidates);
                    ambiguity_group_rows
                        .entry(candidate_ids)
                        .or_default()
                        .push(obj.clone());
                }
            }
        }
    }

    let mut ambiguity_groups = Vec::new();
    for (candidate_ids, rows) in ambiguity_group_rows {
        let member_maps: Vec<&Map<String, Value>> = rows.iter().collect();
        let revision = solstone_core_entity::ambiguity_group_revision(&candidate_ids, &member_maps);
        let candidates = ambiguity_group_candidates
            .get(&candidate_ids)
            .cloned()
            .unwrap_or_default();
        // The names closest to a match come first: the page asks about a few at
        // a time.
        let mut rows = rows;
        rows.sort_by(|left, right| closest_score(right).total_cmp(&closest_score(left)));
        let mut members = Vec::new();
        let mut strength = 0;
        for r in rows {
            let ambiguity_id = r
                .get("ambiguity_id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let normalized_query = r
                .get("normalized_query")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let query = r
                .get("original_query")
                .or_else(|| r.get("latest_query"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let occurrence_count = r
                .get("occurrence_count")
                .and_then(Value::as_i64)
                .unwrap_or(1);
            strength += occurrence_count;
            let origin_keys = r
                .get("origin_keys")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            members.push(json!({
                "ambiguity_id": ambiguity_id,
                "normalized_query": normalized_query,
                "query": query,
                "occurrence_count": occurrence_count,
                "origin_keys": origin_keys,
                "scope": r.get("scope"),
                "origins": r.get("origins"),
            }));
        }
        // How often its names came up together puts a group where it stands.
        ambiguity_groups.push(json!({
            "key": candidate_ids.join(" "),
            "strength": strength,
            "composite": strength as f64,
            "candidate_ids": candidate_ids,
            "revision": revision,
            "candidates": candidates,
            "members": members,
        }));
    }

    let speaker_items = visible_speakers(
        root,
        speaker_store::load_candidates(root).map_err(|error| error.to_string())?,
    )
    .map(speaker_item)
    .collect::<Vec<_>>();
    let mut state = json!({
        "facet_items": sorted(facet_items),
        "entity_items": sorted(entity_items),
        "ambiguity_items": sorted(ambiguity_items),
        "ambiguity_groups": sorted(ambiguity_groups),
        "set_aside_items": sorted(set_aside_items),
        "speaker_items": sorted(speaker_items),
        "facet_titles": facet_titles(root),
        "copy": copy::payload(locale),
    });
    if query.group.is_none() {
        let limit = query
            .limit
            .map(|n| page_limit(Some(n)))
            .unwrap_or(usize::MAX);
        let (items, total) = pair_page(root, 0, limit, owner_view)?;
        if query.limit.is_some() {
            state = first_pages(state, query.limit);
            state["totals"]["pair"] = json!(total);
        }
        state["speaker_candidate_pair_items"] = Value::Array(items);
        if owner_view {
            title_moments(root, locale, &mut state["facet_items"]);
            prepare_candidates(root, &mut state["ambiguity_groups"]);
        }
    }
    Ok(state)
}

/// Puts on each moment behind these facet suggestions the title of the activity
/// it belongs to now. One with none keeps its day and time.
fn title_moments(root: &Path, locale: &str, items: &mut Value) {
    let mut titles = solstone_core_facets::MomentTitles::new(root, locale);
    for sample in items
        .as_array_mut()
        .into_iter()
        .flatten()
        .filter_map(|item| item["evidence"].get_mut("samples")?.as_array_mut())
        .flatten()
        .filter_map(Value::as_object_mut)
    {
        let text = |field| {
            sample
                .get(field)
                .and_then(Value::as_str)
                .unwrap_or_default()
        };
        let stream = match text("stream") {
            "" => solstone_core_journal_io::DEFAULT_STREAM,
            stream => stream,
        };
        if let Some(title) = titles.of(text("day"), stream, text("segment")) {
            sample.insert("title".to_owned(), Value::String(title));
        }
    }
}

// Match the facet side of group resolution without rereading every journal
// identity for each name. Link directories need not be named after their id.
fn attached_ids(
    root: &Path,
    facet: &str,
) -> Result<HashSet<String>, solstone_core_facets::FacetStoreError> {
    let mut ids = HashSet::new();
    for dir in solstone_core_facets::list_facet_entity_directories(root, facet)? {
        if let Some(link) = solstone_core_facets::read_facet_entity_link(root, facet, &dir)?
            && link.value().get("detached") != Some(&Value::Bool(true))
        {
            ids.insert(link.entity_id().to_owned());
        }
    }
    Ok(ids)
}

/// Keep the original candidate_ids and revision for answering. Members of a
/// group can come from different facets and only some may require a person.
fn prepare_candidates(root: &Path, groups: &mut Value) {
    let Some(groups) = groups.as_array_mut().filter(|groups| !groups.is_empty()) else {
        return;
    };
    let scan = solstone_core_entity::read_identity_group_map(root);
    let map = scan.as_ref().ok().filter(|map| map.losers.is_empty());
    // The directory map omits unreadable records. Before removing a missing
    // match or checking a collision, require a complete durable census.
    let needs_census = groups
        .iter()
        .filter_map(|group| group["candidates"].as_array())
        .flatten()
        .filter_map(|candidate| candidate["id"].as_str())
        .any(|id| {
            map.and_then(|m| m.groups.get(id))
                .is_none_or(|dirs| dirs.len() != 1)
        });
    let census = needs_census.then(|| solstone_core_entity::scan_identity_census(root));
    let checked = census.as_ref().and_then(|result| result.as_ref().ok());
    let uncertain = needs_census && checked.is_none_or(|scan| !scan.complete);
    let Some(map) = map.filter(|_| !uncertain) else {
        log::debug!("Keeping suggested matches because the identity census was incomplete");
        // Keep the question, including any type we can still verify.
        let found = scan.as_ref().ok();
        for group in groups {
            for candidate in group["candidates"].as_array_mut().into_iter().flatten() {
                if let Some(id) = candidate["id"].as_str()
                    && let dir = found
                        .and_then(|map| map.groups.get(id))
                        .and_then(|dirs| dirs.first())
                        .map_or(id, String::as_str)
                    && let Ok(Some(identity)) = read_entity_identity(root, dir)
                    && identity.entity_id() == id
                    && let Some(kind) = identity.value().get("type")
                {
                    candidate["type"] = kind.clone();
                }
            }
        }
        return;
    };
    let mut facets = HashMap::new();
    for group in groups {
        let mut checks = Vec::new();
        for member in group["members"].as_array().into_iter().flatten() {
            let scope = &member["scope"];
            let facet = if scope["kind"] == "journal" {
                None
            } else {
                let Some(name) = scope["facet"].as_str() else {
                    break;
                };
                let ids = facets.entry(name.to_owned()).or_insert_with(|| {
                    attached_ids(root, name).map_err(|_| {
                        log::debug!(
                            "Keeping suggested matches because facet links could not be read"
                        );
                    })
                });
                if ids.is_err() {
                    break;
                }
                Some(name.to_owned())
            };
            let person = member["origins"].as_array().is_some_and(|origins| {
                !origins.is_empty()
                    && origins.iter().all(|origin| {
                        matches!(
                            origin["lane"].as_str(),
                            Some("apps.speakers.attribution" | "talent.speaker_attribution")
                        )
                    })
            });
            checks.push((member["ambiguity_id"].clone(), facet, person));
        }
        if checks.is_empty() || checks.len() != group["members"].as_array().map_or(0, Vec::len) {
            continue;
        }
        let Some(candidates) = group["candidates"].as_array_mut() else {
            continue;
        };
        candidates.retain_mut(|candidate| {
            let Some(id) = candidate["id"].as_str() else {
                return false;
            };
            let Some(dirs) = map.groups.get(id) else {
                return false;
            };
            let Ok(Some(identity)) = read_entity_identity(root, &dirs[0]) else {
                return true;
            };
            if identity.entity_id() != id {
                return true;
            }
            if solstone_core_entity::entity_is_hidden(identity.value()) {
                return false;
            }
            let kind = identity.value().get("type").and_then(Value::as_str);
            let is_person = kind == Some("Person");
            let excluded: Vec<_> = checks
                .iter()
                .filter_map(|(member, facet, person)| {
                    let linked = facet
                        .as_ref()
                        .is_none_or(|name| facets[name].as_ref().is_ok_and(|ids| ids.contains(id)));
                    (!linked || (*person && !is_person)).then_some(member)
                })
                .collect();
            if excluded.len() == checks.len() {
                return false;
            }
            if !excluded.is_empty() {
                candidate["excluded_members"] = json!(excluded);
            }
            if let Some(kind) = kind {
                candidate["type"] = Value::String(kind.to_owned());
            }
            true
        });
    }
}

// G2-35: resolve facet slugs to the owner-declared title through the same
// slug -> display-name source thinking's runs facet filter uses
// (`list_declared_facet_names` + `read_facet_declaration`), falling back to
// the raw slug only when a facet has no declared title. Without this,
// curation's own text-munging (`humanizeFacetName` in workspace.html) shows
// storage keys like "solpbc" next to entity names shown in their real form.
fn facet_titles(root: &Path) -> Map<String, Value> {
    list_declared_facet_names(root)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|name| {
            read_facet_declaration(root, &name)
                .ok()
                .flatten()
                .map(|facet| {
                    let title = if facet.title.is_empty() {
                        name.clone()
                    } else {
                        facet.title.clone()
                    };
                    (name, Value::String(title))
                })
        })
        .collect()
}

fn sorted(mut items: Vec<Value>) -> Vec<Value> {
    items.sort_by(|left, right| {
        let left_composite = left
            .get("composite")
            .and_then(Value::as_f64)
            .unwrap_or_default();
        let right_composite = right
            .get("composite")
            .and_then(Value::as_f64)
            .unwrap_or_default();
        solstone_core_entity::cmp_composite_then_key(
            left_composite,
            left["key"].as_str().unwrap_or_default(),
            right_composite,
            right["key"].as_str().unwrap_or_default(),
        )
    });
    items
}

#[allow(clippy::too_many_arguments)] // The API item shape has these exact independent fields.
fn item(
    kind: &str,
    key: String,
    name: Option<String>,
    facet: Option<String>,
    source: Option<String>,
    source_slug: Option<String>,
    target: Option<String>,
    target_slug: Option<String>,
    evidence: Value,
    strength: i64,
) -> Value {
    json!({
        "kind": kind, "key": key, "name": name, "facet": facet,
        "source": source, "source_slug": source_slug, "target": target,
        "target_slug": target_slug, "evidence": evidence,
        "strength": strength, "composite": strength as f64,
    })
}

fn object(row: &Value, key: &str) -> serde_json::Map<String, Value> {
    row.get(key)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

fn facet_item(row: Value) -> Value {
    let strength = solstone_core_entity::json_i64(row.get("count"));
    let mut evidence = object(&row, "evidence");
    evidence.insert("count".to_owned(), Value::from(strength));
    evidence.insert(
        "window_days".to_owned(),
        row.get("window_days").cloned().unwrap_or(Value::Null),
    );
    let key = string(&row, "name_key");
    let name = string_or(&row, "name", &key);
    let group = facet_name_key(&name);
    let mut item = item(
        "facet_candidate",
        key,
        Some(name),
        None,
        None,
        None,
        None,
        None,
        Value::Object(evidence),
        strength,
    );
    // Suggestions with one group name one facet, however each is written.
    item["name_group"] = Value::String(group);
    item
}

fn entity_item(row: Value) -> Value {
    let mut evidence = object(&row, "evidence");
    let strength = solstone_core_entity::json_i64(evidence.get("detection_count"));
    // There is deliberately no native neighborhood/Jaccard reader. Keeping this
    // branch degraded is observable contract: only the strength contributes.
    evidence.insert("composite".to_owned(), Value::from(strength as f64));
    let facet = string(&row, "facet");
    let source_slug = string(&row, "source_slug");
    let target_slug = string(&row, "target_slug");
    item(
        "entity_merge",
        solstone_core_entity::entity_merge_row_key(&facet, &source_slug, &target_slug),
        None,
        Some(facet),
        Some(string_or(&row, "source", &source_slug)),
        Some(source_slug),
        Some(string_or(&row, "target", &target_slug)),
        Some(target_slug),
        Value::Object(evidence),
        strength,
    )
}

fn closest_score(row: &Map<String, Value>) -> f64 {
    row.get("ranked_candidates")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|candidate| candidate.get("score").and_then(Value::as_f64))
        .fold(0.0, f64::max)
}

fn ambiguity_item(row: Value) -> Value {
    let query = row
        .get("original_query")
        .or_else(|| row.get("latest_query"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let mut evidence = serde_json::Map::new();
    for key in [
        "observed_tier",
        "ranked_candidates",
        "origins",
        "occurrence_count",
    ] {
        evidence.insert(
            key.to_owned(),
            row.get(key).cloned().unwrap_or_else(|| {
                if key == "ranked_candidates" || key == "origins" {
                    json!([])
                } else {
                    Value::from(0)
                }
            }),
        );
    }
    item(
        "entity_ambiguity",
        string(&row, "ambiguity_id"),
        Some(query.clone()),
        None,
        Some(query),
        None,
        None,
        None,
        Value::Object(evidence),
        solstone_core_entity::json_i64(row.get("occurrence_count")),
    )
}

fn set_aside_merge_item(row: Value) -> Value {
    let mut entity = entity_item(row.clone());
    let reason = row
        .get("review")
        .and_then(Value::as_object)
        .and_then(|r| r.get("suppression"))
        .and_then(Value::as_object)
        .and_then(|s| s.get("reason"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let facet = string(&row, "facet");
    let source_slug = string(&row, "source_slug");
    let target_slug = string(&row, "target_slug");
    let key = solstone_core_entity::entity_merge_row_key(&facet, &source_slug, &target_slug);
    if let Some(obj) = entity.as_object_mut() {
        obj.insert("kind".to_owned(), json!("entity_merge_set_aside"));
        obj.insert("reason".to_owned(), Value::String(reason));
        obj.insert("restore_id".to_owned(), Value::String(key));
        obj.insert("restore".to_owned(), json!({"target":"merge_candidate", "facet":facet, "source_slug":source_slug, "target_slug":target_slug}));
        obj.insert(
            "target_name".to_owned(),
            row.get("target").cloned().unwrap_or(Value::Null),
        );
        obj.insert("target".to_owned(), json!("merge_candidate"));
        obj.insert(
            "review".to_owned(),
            row.get("review").cloned().unwrap_or(Value::Null),
        );
    }
    entity
}

const MAX_SET_ASIDE_ORIGIN_DAYS: usize = 12;

fn compact_set_aside_origins(origins: Value) -> Value {
    let Some(arr) = origins.as_array() else {
        return json!([]);
    };
    let mut by_day: std::collections::BTreeMap<String, Value> = std::collections::BTreeMap::new();
    let mut dateless: Vec<Value> = Vec::new();
    for origin in arr {
        if let Some(day) = origin
            .get("day")
            .and_then(Value::as_str)
            .filter(|d| d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit()))
        {
            by_day
                .entry(day.to_owned())
                .or_insert_with(|| origin.clone());
        } else if dateless.len() < MAX_SET_ASIDE_ORIGIN_DAYS {
            dateless.push(origin.clone());
        }
    }
    let mut compacted: Vec<Value> = by_day
        .into_iter()
        .rev()
        .take(MAX_SET_ASIDE_ORIGIN_DAYS)
        .map(|(_, v)| v)
        .collect();
    if compacted.is_empty() {
        compacted = dateless;
    }
    Value::Array(compacted)
}

fn set_aside_ambiguity_item(row: Value) -> Value {
    let mut amb = ambiguity_item(row.clone());
    if let Some(evidence) = amb.get_mut("evidence").and_then(Value::as_object_mut)
        && let Some(origins) = evidence.remove("origins")
    {
        evidence.insert("origins".to_owned(), compact_set_aside_origins(origins));
    }
    let reason = row
        .get("review")
        .and_then(Value::as_object)
        .and_then(|r| r.get("suppression"))
        .and_then(Value::as_object)
        .and_then(|s| s.get("reason"))
        .and_then(Value::as_str)
        .or_else(|| row.pointer("/review/choice/reason").and_then(Value::as_str))
        .unwrap_or_default()
        .to_owned();
    let ambiguity_id = string(&row, "ambiguity_id");
    if let Some(obj) = amb.as_object_mut() {
        obj.insert("kind".to_owned(), json!("entity_ambiguity_set_aside"));
        obj.insert("reason".to_owned(), Value::String(reason));
        obj.insert("restore_id".to_owned(), Value::String(ambiguity_id));
        obj.insert(
            "restore".to_owned(),
            json!({"target":"ambiguity", "ambiguity_id":row.get("ambiguity_id")}),
        );
        obj.insert(
            "query".to_owned(),
            row.get("latest_query").cloned().unwrap_or(Value::Null),
        );
        obj.insert("target".to_owned(), json!("ambiguity"));
        obj.insert(
            "review".to_owned(),
            row.get("review").cloned().unwrap_or(Value::Null),
        );
    }
    amb
}

struct SpeakerVisibilityState {
    refusals: solstone_core_entity::PairRefusals<'static>,
    identities: solstone_core_entity::EntityIdentityMap,
}

fn load_speaker_visibility(root: &Path) -> Result<SpeakerVisibilityState, String> {
    Ok(SpeakerVisibilityState {
        refusals: solstone_core_entity::PairRefusals::load(root)?,
        identities: read_identity_map(root).map_err(|error| error.to_string())?,
    })
}

fn visible_speakers(root: &Path, rows: Vec<Value>) -> impl Iterator<Item = Value> + '_ {
    let has_candidates = rows.iter().any(|row| {
        let status = row.get("status").and_then(Value::as_str);
        status == Some("open")
            || (status == Some("suppressed")
                && row.get("suppressed_by_keep_separate") == Some(&Value::Bool(true)))
    });
    let state = if !has_candidates {
        None
    } else {
        load_speaker_visibility(root)
            .map_err(|error| {
                log::warn!(
                    "curation: speaker candidate visibility check failed ({error}); hiding speaker candidates"
                );
                error
            })
            .ok()
    };
    rows.into_iter().filter(move |row| {
        let Some(state) = state.as_ref() else {
            return false;
        };
        let status = row.get("status").and_then(Value::as_str);
        if status != Some("open")
            && !(status == Some("suppressed")
                && row.get("suppressed_by_keep_separate") == Some(&Value::Bool(true)))
        {
            return false;
        }
        let source = row["source_id"].as_str().unwrap_or_default();
        let target = row["target_id"].as_str().unwrap_or_default();
        let count = solstone_core_entity::json_i64(row["evidence"].get("detection_count")).max(1);
        let merges = state.refusals.merges();
        merges
            .canonical_pair(source, target)
            .is_ok_and(|pair| pair.is_some())
            && state.refusals.refused_at(source, target, count) == Ok(false)
            && [source, target]
                .into_iter()
                .all(|id| can_have_a_voice(root, &state.identities, id))
    })
}

/// Whether the entity `id` is here, shown, and a person as far as anyone knows.
/// One that is gone, hidden or merged into another has no voice to match, nor
/// has one the owner made something else, and none of them can be merged.
fn can_have_a_voice(
    root: &Path,
    identities: &solstone_core_entity::EntityIdentityMap,
    id: &str,
) -> bool {
    let Some(dir) = identities.resolved.get(id) else {
        return false;
    };
    match read_entity_identity(root, dir) {
        Ok(Some(identity)) => {
            !solstone_core_entity::entity_is_hidden(identity.value())
                && solstone_core_entity::entity_type_is_person(
                    identity.value().get("type").and_then(Value::as_str),
                )
        }
        _ => true,
    }
}

fn speaker_item(row: Value) -> Value {
    let mut evidence = object(&row, "evidence");
    let similarity = row
        .get("similarity")
        .and_then(Value::as_f64)
        .unwrap_or_default();
    evidence.insert("similarity".to_owned(), Value::from(similarity));
    evidence.insert(
        "readiness".to_owned(),
        row.get("readiness").cloned().unwrap_or(Value::Null),
    );
    let source_slug = string(&row, "source_id");
    let target_slug = string(&row, "target_id");
    item(
        "speaker_name_variant",
        speaker_key(&source_slug, &target_slug),
        None,
        None,
        Some(string_or(&row, "source_label", &source_slug)),
        Some(source_slug),
        Some(string_or(&row, "target_label", &target_slug)),
        Some(target_slug),
        Value::Object(evidence),
        (similarity * 100.0).round() as i64,
    )
}

/// How much the two voices of a pair are heard, the quieter one first: a pair
/// matters when both of its voices are heard a lot, and a voice heard often
/// would otherwise put every pair it is in at the top.
fn pair_heard(row: &Value) -> (i64, i64) {
    let heard = |key: &str| solstone_core_entity::json_i64(row["evidence"].get(key));
    let (source, target) = (heard("source_intervals"), heard("target_intervals"));
    (source.min(target), source.max(target))
}

// Rank by how much the voices are heard, then by the same rounded score and
// canonical key as the full list. Only the requested rows need recording
// lookups and copies of the evidence. The words said are the owner's to read,
// so only the page asks for them.
fn pair_page(
    root: &Path,
    offset: usize,
    limit: usize,
    with_words: bool,
) -> Result<(Vec<Value>, usize), String> {
    let mut rows = pair_store::load_candidates(root)
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter(|row| row.get("status").and_then(Value::as_str) == Some("open"))
        .map(|row| {
            let similarity = row["similarity"]
                .as_f64()
                .or_else(|| row["evidence"]["similarity"].as_f64())
                .unwrap_or_default();
            let score = (similarity * 100.0).round() as i64;
            let key = pair_key(&string(&row, "anchor_a"), &string(&row, "anchor_b"));
            (score, key, similarity, row)
        })
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| {
        pair_heard(&right.3)
            .cmp(&pair_heard(&left.3))
            .then_with(|| {
                solstone_core_entity::cmp_composite_then_key(
                    left.0 as f64,
                    &left.1,
                    right.0 as f64,
                    &right.1,
                )
            })
    });
    let total = rows.len();
    let mut removed_segments = std::collections::HashMap::new();
    let mut transcripts = std::collections::HashMap::new();
    let items = rows
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(score, key, similarity, row)| {
            let mut item = pair_item(root, row, key, similarity, score, &mut removed_segments);
            if with_words {
                add_pair_words(root, &mut item, &mut transcripts);
            }
            item
        })
        .collect();
    Ok((items, total))
}

fn pair_item(
    root: &Path,
    row: Value,
    key: String,
    similarity: f64,
    score: i64,
    removed_segments: &mut std::collections::HashMap<(String, String, String), bool>,
) -> Value {
    let mut evidence = object(&row, "evidence");
    // A recording in the trash, or erased, is never offered to listen to.
    for side in ["source_samples", "target_samples"] {
        if let Some(Value::Array(samples)) = evidence.get_mut(side) {
            samples.retain(|sample| {
                let field = |key: &str| {
                    sample
                        .get(key)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                };
                !*removed_segments
                    .entry((field("day"), field("stream"), field("segment_key")))
                    .or_insert_with(|| {
                        solstone_core_speaker_resolve::owner_candidate_hydrate::sample_removed(
                            root, sample,
                        )
                    })
            });
        }
    }
    evidence.insert("similarity".to_owned(), Value::from(similarity));
    let source_slug = string(&row, "anchor_a");
    let target_slug = string(&row, "anchor_b");
    item(
        "speaker_candidate_pair",
        key,
        None,
        None,
        Some("candidate A".to_owned()),
        Some(source_slug),
        Some("candidate B".to_owned()),
        Some(target_slug),
        Value::Object(evidence),
        score,
    )
}

/// The most of one line a pair shows for a recording.
const PAIR_WORDS_MAX_CHARS: usize = 140;

type PairTranscripts =
    std::collections::HashMap<PathBuf, Vec<solstone_core_speaker_id::transcript::TranscriptRow>>;

/// Give each recording of a pair something its voice said there, and where that
/// starts, and put the recordings that have words first.
fn add_pair_words(root: &Path, item: &mut Value, transcripts: &mut PairTranscripts) {
    for side in ["source_samples", "target_samples"] {
        let Some(samples) = item["evidence"].get_mut(side).and_then(Value::as_array_mut) else {
            continue;
        };
        for sample in samples.iter_mut() {
            let Some((words, starts_at)) = sample_words(root, sample, transcripts) else {
                continue;
            };
            sample["words"] = Value::String(words);
            if let Some(starts_at) = starts_at {
                sample["words_start_s"] = json!(starts_at);
            }
        }
        samples.sort_by_key(|sample| sample.get("words").is_none());
    }
}

/// The longest line the sample's voice said in its recording. The suggestion
/// carries the voice's number in that recording's transcript; -1 is a recording
/// with one voice, whose lines are all that voice's.
fn sample_words(
    root: &Path,
    sample: &Value,
    transcripts: &mut PairTranscripts,
) -> Option<(String, Option<f64>)> {
    let voice = sample.get("cluster_label")?.as_i64()?;
    let audio = resolve_serve_audio_path(root, sample.get("audio_url")?.as_str()?)?;
    let transcript = audio.with_extension("jsonl");
    let rows = transcripts.entry(transcript).or_insert_with_key(|path| {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| {
                solstone_core_speaker_id::transcript::read_transcript_rows(&bytes).ok()
            })
            .map(|read| read.rows)
            .unwrap_or_default()
    });
    let text = |row: &Value| -> String {
        row.get("text")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut longest: Option<(usize, String, &Value)> = None;
    for row in rows.iter() {
        if voice != -1 && row.value.get("speaker").and_then(Value::as_i64) != Some(voice) {
            continue;
        }
        let words = text(&row.value);
        let length = words.chars().count();
        if length > longest.as_ref().map_or(0, |(length, _, _)| *length) {
            longest = Some((length, words, &row.value));
        }
    }
    let (_, words, row) = longest?;
    let segment = sample.get("segment_key").and_then(Value::as_str)?;
    let (starts_at, _) =
        solstone_core_speaker_resolve::owner_candidate_hydrate::row_playback_range(row, segment);
    Some((clip_words(&words, PAIR_WORDS_MAX_CHARS), starts_at))
}

/// `words` cut to at most `max` characters, at the end of a word when it has one.
fn clip_words(words: &str, max: usize) -> String {
    if words.chars().count() <= max {
        return words.to_owned();
    }
    let room = words.chars().take(max).collect::<String>();
    // Some languages rarely use a space; don't lose most of a line to one.
    let kept = match room.rfind(' ').filter(|end| *end >= room.len() / 2) {
        Some(end) => room[..end].to_owned(),
        None => words.chars().take(max - 1).collect(),
    };
    format!("{kept}…")
}

fn strip_missing_pair_audio_in_state(root: &Path, state: &mut Value) {
    if let Some(items) = state
        .get_mut("speaker_candidate_pair_items")
        .and_then(Value::as_array_mut)
    {
        strip_missing_pair_audio_in_items(root, items);
    }
}

fn strip_missing_pair_audio_in_page(root: &Path, page: &mut Value) {
    if let Some(items) = page.get_mut("items").and_then(Value::as_array_mut) {
        strip_missing_pair_audio_in_items(root, items);
    }
}

fn strip_missing_pair_audio_in_items(root: &Path, items: &mut [Value]) {
    let mut exists_cache = std::collections::HashMap::new();
    for item in items {
        let Some(evidence) = item.get_mut("evidence").and_then(Value::as_object_mut) else {
            continue;
        };
        for side in ["source_samples", "target_samples"] {
            let Some(samples) = evidence.get_mut(side).and_then(Value::as_array_mut) else {
                continue;
            };
            for sample in samples {
                let Some(obj) = sample.as_object_mut() else {
                    continue;
                };
                let missing = obj
                    .get("audio_url")
                    .and_then(Value::as_str)
                    .is_some_and(|url| !serve_audio_file_exists(root, url, &mut exists_cache));
                if missing {
                    obj.remove("audio_url");
                }
            }
        }
    }
}

fn serve_audio_file_exists(
    root: &Path,
    audio_url: &str,
    cache: &mut std::collections::HashMap<String, bool>,
) -> bool {
    if let Some(&exists) = cache.get(audio_url) {
        return exists;
    }
    let exists = resolve_serve_audio_path(root, audio_url).is_some_and(|path| path.is_file());
    cache.insert(audio_url.to_owned(), exists);
    exists
}

fn resolve_serve_audio_path(root: &Path, audio_url: &str) -> Option<PathBuf> {
    const PREFIX: &str = "/app/speakers/api/serve_audio/";
    let rest = audio_url.strip_prefix(PREFIX)?;
    let rest = rest.split('?').next().unwrap_or(rest);
    let (day, rel_encoded) = rest.split_once('/')?;
    if day.len() != 8 || !day.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let rel = percent_decode_utf8(rel_encoded)?;
    let mut path = root.join("chronicle").join(day);
    let mut has_component = false;
    for component in Path::new(&rel).components() {
        match component {
            std::path::Component::Normal(part) => {
                path.push(part);
                has_component = true;
            }
            _ => return None,
        }
    }
    has_component.then_some(path)
}

fn percent_decode_utf8(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = hex_nibble(bytes[i + 1])?;
            let lo = hex_nibble(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn string(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}
fn string_or(row: &Value, key: &str, fallback: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_owned()
}
fn speaker_key(a: &str, b: &str) -> String {
    if a <= b {
        format!("{a}|{b}")
    } else {
        format!("{b}|{a}")
    }
}
fn pair_key(a: &str, b: &str) -> String {
    if a <= b {
        json!([a, b]).to_string()
    } else {
        json!([b, a]).to_string()
    }
}

async fn entity_preview(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    let (facet, source, target) = match entity_fields(&body) {
        Ok(fields) => fields,
        Err(response) => return *response,
    };
    let candidate = match entity_candidate(&root, &facet, &source, &target) {
        Ok(Some(value)) => value,
        Ok(None) => {
            return result_error(
                "entity_merge",
                entity_key(&facet, &source, &target),
                &text(
                    locale,
                    "journal.window.facets.curation.response.candidate.absent",
                ),
            );
        }
        Err(error) => return internal(error),
    };
    if string(&candidate, "status") != "open" {
        return result_error(
            "entity_merge",
            entity_key(&facet, &source, &target),
            &strings(
                locale,
                "journal.window.facets.curation.response.candidate.preview.status",
                [("status", &string(&candidate, "status"))],
            ),
        );
    }
    // Photos and facet links remain unmeasured by this preview. The source's
    // name is kept as an alias, as the accept below keeps it.
    match preview_entity_merge(&root, &source, &target, KEEP_SOURCE_NAME) {
        Ok(preview) => Json(json!({"status":"preview","kind":"entity_merge","key":entity_key(&facet,&source,&target),"merge":{"would_identity":{"akas_added":preview.aliases_added,"emails_added_count":preview.emails_added}},"preview":{"akas_added":preview.aliases_added,"emails_added_count":preview.emails_added,"voiceprints_added": preview.voiceprints_added,
        "voiceprints_target_total": preview.voiceprints_target_total,
        "notes_on_source": preview.notes_on_source,
        "speaker_labels": preview.speaker_labels,
        "activity_records": preview.activity_records,"other_changes_not_previewed":true}})).into_response(),
        Err(error) => result_error("entity_merge", entity_key(&facet, &source, &target), &error.to_string()),
    }
}

async fn entity_accept(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    entity_transition(&root, body, true, locale)
}
async fn entity_dismiss(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    entity_transition(&root, body, false, locale)
}

fn entity_transition(root: &Path, body: Value, accept: bool, locale: &str) -> Response {
    let (facet, source, target) = match entity_fields(&body) {
        Ok(fields) => fields,
        Err(response) => return *response,
    };
    match entity_transition_value(root, &facet, &source, &target, accept, locale) {
        Ok(value) => result_response(value),
        Err(TransitionFailure::Busy) => busy(ENTITY_BUSY),
        Err(TransitionFailure::Internal(error)) => internal(error),
    }
}

/// Why a suggestion can't be accepted once its two are a person and a place:
/// one of them has changed since it was made.
fn no_longer_one(root: &Path, source: &str, target: &str, locale: &str) -> Option<String> {
    read_identity_map(root)
        .is_ok_and(|saved| saved.is_person_and_place(root, source, target))
        .then(|| solstone_core_entity::EntityMergeRefusal::Changed.render(locale))
}

fn entity_transition_value(
    root: &Path,
    facet: &str,
    source: &str,
    target: &str,
    accept: bool,
    locale: &str,
) -> Result<Value, TransitionFailure> {
    let key = entity_key(facet, source, target);
    let candidate = match entity_candidate(root, facet, source, target) {
        Ok(Some(value)) => value,
        Ok(None) => {
            return Ok(result_error_value(
                "entity_merge",
                key,
                &text(
                    locale,
                    "journal.window.facets.curation.response.candidate.absent",
                ),
            ));
        }
        Err(error) => return Err(TransitionFailure::Internal(error)),
    };
    let status = string(&candidate, "status");
    if accept && status == "accepted" {
        let merge_id = merge_id(&candidate);
        return Ok(
            json!({"status":"already_accepted","kind":"entity_merge","key":key,"candidate":candidate,"merge_id":merge_id}),
        );
    }
    if !accept && status == "dismissed" {
        return Ok(
            json!({"status":"already_dismissed","kind":"entity_merge","key":key,"candidate":candidate}),
        );
    }
    if status != "open" {
        return Ok(result_error_value(
            "entity_merge",
            key,
            &strings(
                locale,
                if accept {
                    "journal.window.facets.curation.response.candidate.accept.status"
                } else {
                    "journal.window.facets.curation.response.candidate.dismiss.status"
                },
                [("status", &status)],
            ),
        ));
    }
    if accept {
        if let Some(merge_id) = standing_merge_for(root, source, target)? {
            return match accept_merge_candidate(root, facet, source, target, &merge_id) {
                Ok(Some(candidate)) => Ok(
                    json!({"status":"accepted","kind":"entity_merge","key":key,"merge":Value::Null,"candidate":candidate,"merge_id":merge_id}),
                ),
                Ok(None) => Ok(result_error_value(
                    "entity_merge",
                    key,
                    &text(
                        locale,
                        "journal.window.facets.curation.response.candidate.absent",
                    ),
                )),
                Err(error) if entity_busy(&error) => Err(TransitionFailure::Busy),
                Err(error) => Err(TransitionFailure::Internal(error.to_string())),
            };
        }
        if let Some(changed) = no_longer_one(root, source, target, locale) {
            return Ok(result_error_value("entity_merge", key, &changed));
        }
        let report = match commit_entity_merge(
            root,
            source,
            target,
            KEEP_SOURCE_NAME,
            &unresolved_voiceprint_encoder(),
        ) {
            Ok(report) => report,
            Err(error) if merge_busy(&error) => return Err(TransitionFailure::Busy),
            Err(error) => return Ok(result_error_value("entity_merge", key, &error.to_string())),
        };
        let merge_id = report.merge_id.clone();
        return match accept_merge_candidate(root, facet, source, target, &merge_id) {
            Ok(Some(candidate)) => Ok(
                json!({"status":"accepted","kind":"entity_merge","key":key,"merge":merge_report_value(&report),"candidate":candidate,"merge_id":merge_id}),
            ),
            Ok(None) => Ok(result_error_value(
                "entity_merge",
                key,
                &text(
                    locale,
                    "journal.window.facets.curation.response.candidate.absent",
                ),
            )),
            Err(error) if entity_busy(&error) => Err(TransitionFailure::Busy),
            Err(error) => Err(TransitionFailure::Internal(error.to_string())),
        };
    }
    match dismiss_merge_candidate(root, facet, source, target) {
        Ok(Some(candidate)) => {
            Ok(json!({"status":"dismissed","kind":"entity_merge","key":key,"candidate":candidate}))
        }
        Ok(None) => Ok(result_error_value(
            "entity_merge",
            key,
            &text(
                locale,
                "journal.window.facets.curation.response.candidate.absent",
            ),
        )),
        Err(error) if entity_busy(&error) => Err(TransitionFailure::Busy),
        Err(error) => Err(TransitionFailure::Internal(error.to_string())),
    }
}

async fn entity_accept_batch(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    entity_batch(&root, body, true, locale)
}
async fn entity_dismiss_batch(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    entity_batch(&root, body, false, locale)
}

fn entity_batch(root: &Path, body: Value, accept: bool, locale: &str) -> Response {
    let Some(items) = body
        .get("items")
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
    else {
        return missing("items");
    };
    let mut results = Vec::new();
    let mut ok = 0;
    // A pair surfaced in several facets merges once; its other rows are
    // accepted with that merge, which entity_transition_value finds itself.
    for row in items {
        let facet = string(row, "facet");
        let source = string(row, "source_slug");
        let target = string(row, "target_slug");
        let result = if facet.is_empty() || source.is_empty() || target.is_empty() {
            json!({"facet":facet,"source_slug":source,"target_slug":target,"status":"error","error":text(locale, "journal.window.facets.curation.response.batch.candidate.identity.missing")})
        } else {
            match entity_transition_value(root, &facet, &source, &target, accept, locale) {
                Ok(value) => batch_item_result(&facet, &source, &target, value, accept),
                // Batch paths retain per-item reporting instead of exposing a
                // route-level timeout.
                Err(TransitionFailure::Busy) => {
                    json!({"facet":facet,"source_slug":source,"target_slug":target,"status":"error","error":text(locale, ENTITY_BUSY)})
                }
                Err(TransitionFailure::Internal(error)) => {
                    json!({"facet":facet,"source_slug":source,"target_slug":target,"status":"error","error":error})
                }
            }
        };
        if success_status(&result, accept) {
            ok += 1;
        }
        results.push(result);
    }
    Json(json!({"results":results, if accept {"accepted"} else {"dismissed"}:ok, "failed":items.len()-ok})).into_response()
}

async fn speaker_preview(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    let (_, source, target) = match speaker_fields(&body) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    let candidate = match find_speaker(&root, &source, &target) {
        Ok(Some(candidate)) => candidate,
        Ok(None) => {
            return result_error(
                "speaker_name_variant",
                speaker_key(&source, &target),
                &text(
                    locale,
                    "journal.window.facets.curation.response.candidate.absent",
                ),
            );
        }
        Err(error) => return internal(error),
    };
    if !speaker_can_be_answered(&root, &candidate) {
        return result_error(
            "speaker_name_variant",
            speaker_key(&source, &target),
            &strings(
                locale,
                "journal.window.facets.curation.response.candidate.preview.status",
                [("status", &string(&candidate, "status"))],
            ),
        );
    }
    // Photos and facet links remain unmeasured by this preview.
    match preview_entity_merge(&root,&source,&target,EntityMergeOptions { keep_source_as_aka: true }) { Ok(preview) => Json(json!({"status":"preview","kind":"speaker_name_variant","key":speaker_key(&source,&target),"merge":{"would_identity":{"akas_added":preview.aliases_added,"emails_added_count":preview.emails_added}},"preview":{"akas_added":preview.aliases_added,"emails_added_count":preview.emails_added,"voiceprints_added": preview.voiceprints_added,
        "voiceprints_target_total": preview.voiceprints_target_total,
        "notes_on_source": preview.notes_on_source,
        "speaker_labels": preview.speaker_labels,
        "activity_records": preview.activity_records,"other_changes_not_previewed":true}})).into_response(), Err(error) => result_error("speaker_name_variant",speaker_key(&source,&target),&error.to_string()) }
}

async fn speaker_accept(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    speaker_transition(&root, body, true, locale)
}
async fn speaker_dismiss(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    speaker_transition(&root, body, false, locale)
}
fn speaker_transition(root: &Path, body: Value, accept: bool, locale: &str) -> Response {
    let (_, source, target) = match speaker_fields(&body) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    match speaker_transition_value(root, &source, &target, accept, locale) {
        Ok(value) => result_response(value),
        Err(TransitionFailure::Busy) => busy(SPEAKER_BUSY),
        Err(TransitionFailure::Internal(error)) => internal(error),
    }
}

/// The merge a suggestion for a pair already merged elsewhere is accepted
/// against, as the entities app does; see `standing_merge_for_suggestion`.
fn standing_merge_for(
    root: &Path,
    source: &str,
    target: &str,
) -> Result<Option<String>, TransitionFailure> {
    standing_merge_for_suggestion(root, source, target).map_err(|error| {
        if entity_busy(&error) {
            TransitionFailure::Busy
        } else {
            TransitionFailure::Internal(error.to_string())
        }
    })
}

/// Whether entity `target` goes by `name`, as its name or another name, or
/// `None` when `target` can't be read. An empty name asks for nothing.
fn answers_to(root: &Path, target: &str, name: &str) -> Result<Option<bool>, TransitionFailure> {
    let internal = |error: EntityStoreError| TransitionFailure::Internal(error.to_string());
    let map = read_identity_map(root).map_err(internal)?;
    let Some(dir) = map.resolved.get(target) else {
        return Ok(None);
    };
    let Some(identity) = read_entity_identity(root, dir).map_err(internal)? else {
        return Ok(None);
    };
    let name = name.trim().to_lowercase();
    if name.is_empty() {
        return Ok(Some(true));
    }
    let value = identity.value();
    Ok(Some(
        std::iter::once(value.get("name"))
            .chain(
                value
                    .get("aka")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .map(Some),
            )
            .filter_map(|value| value.and_then(Value::as_str))
            .any(|known| known.trim().to_lowercase() == name),
    ))
}

/// Whether the suggestion is open, or set aside for an answer that no longer
/// stands, in which case the page shows it again.
fn speaker_can_be_answered(root: &Path, candidate: &Value) -> bool {
    match candidate["status"].as_str() {
        Some("open") => true,
        Some("suppressed") => visible_speakers(root, vec![candidate.clone()])
            .next()
            .is_some(),
        _ => false,
    }
}

fn speaker_transition_value(
    root: &Path,
    source: &str,
    target: &str,
    accept: bool,
    locale: &str,
) -> Result<Value, TransitionFailure> {
    let key = speaker_key(source, target);
    let candidate = match find_speaker(root, source, target) {
        Ok(Some(value)) => value,
        Ok(None) => {
            return Ok(result_error_value(
                "speaker_name_variant",
                key,
                &text(
                    locale,
                    "journal.window.facets.curation.response.candidate.absent",
                ),
            ));
        }
        Err(error) => return Err(TransitionFailure::Internal(error)),
    };
    let status = string(&candidate, "status");
    if accept && status == "accepted" {
        let merge_id = merge_id(&candidate);
        return Ok(
            json!({"status":"already_accepted","kind":"speaker_name_variant","key":key,"candidate":candidate,"merge_id":merge_id}),
        );
    }
    if !accept && status == "dismissed" {
        return Ok(
            json!({"status":"already_dismissed","kind":"speaker_name_variant","key":key,"candidate":candidate}),
        );
    }
    if !speaker_can_be_answered(root, &candidate) {
        return Ok(result_error_value(
            "speaker_name_variant",
            key,
            &strings(
                locale,
                if accept {
                    "journal.window.facets.curation.response.candidate.accept.status"
                } else {
                    "journal.window.facets.curation.response.candidate.dismiss.status"
                },
                [("status", &status)],
            ),
        ));
    }
    if accept {
        if let Some(merge_id) = standing_merge_for(root, source, target)? {
            // This suggestion asks for the source's name to stay on the
            // target; a merge made elsewhere may not have kept it.
            let name = string(&candidate, "source_label");
            // A target that is gone too can't take the name; the merge below
            // says why.
            let answers = answers_to(root, target, &name)?;
            if answers == Some(false) {
                let kept = Some(string(&candidate, "target_label"))
                    .filter(|label| !label.is_empty())
                    .unwrap_or_else(|| target.to_owned());
                return Ok(result_error_value(
                    "speaker_name_variant",
                    key,
                    &strings(
                        locale,
                        "journal.window.facets.curation.response.candidate.kept.name.missing",
                        [("name", &name), ("kept", &kept)],
                    ),
                ));
            }
            if answers.is_some() {
                return match speaker_store::accept_candidate(root, source, target, Some(&merge_id))
                {
                    Ok(Some(candidate)) => Ok(
                        json!({"status":"accepted","kind":"speaker_name_variant","key":key,"merge":Value::Null,"candidate":candidate,"merge_id":merge_id}),
                    ),
                    Ok(None) => Ok(result_error_value(
                        "speaker_name_variant",
                        key,
                        &text(
                            locale,
                            "journal.window.facets.curation.response.candidate.absent",
                        ),
                    )),
                    Err(error) if speaker_busy(&error) => Err(TransitionFailure::Busy),
                    Err(error) => Err(TransitionFailure::Internal(error.to_string())),
                };
            }
        }
        if let Some(changed) = no_longer_one(root, source, target, locale) {
            return Ok(result_error_value("speaker_name_variant", key, &changed));
        }
        let report = match commit_entity_merge(
            root,
            source,
            target,
            EntityMergeOptions {
                keep_source_as_aka: true,
            },
            &unresolved_voiceprint_encoder(),
        ) {
            Ok(report) => report,
            Err(error) if merge_busy(&error) => return Err(TransitionFailure::Busy),
            Err(error) => {
                return Ok(result_error_value(
                    "speaker_name_variant",
                    key,
                    &error.to_string(),
                ));
            }
        };
        let merge_id = report.merge_id.clone();
        return match speaker_store::accept_candidate(root, source, target, Some(&merge_id)) {
            Ok(Some(candidate)) => Ok(
                json!({"status":"accepted","kind":"speaker_name_variant","key":key,"merge":merge_report_value(&report),"candidate":candidate,"merge_id":merge_id}),
            ),
            Ok(None) => Ok(result_error_value(
                "speaker_name_variant",
                key,
                &text(
                    locale,
                    "journal.window.facets.curation.response.candidate.absent",
                ),
            )),
            Err(error) if speaker_busy(&error) => Err(TransitionFailure::Busy),
            Err(error) => Err(TransitionFailure::Internal(error.to_string())),
        };
    }
    match speaker_store::dismiss_candidate(root, source, target) {
        Ok(Some(candidate)) => Ok(
            json!({"status":"dismissed","kind":"speaker_name_variant","key":key,"candidate":candidate}),
        ),
        Ok(None) => Ok(result_error_value(
            "speaker_name_variant",
            key,
            &text(
                locale,
                "journal.window.facets.curation.response.candidate.absent",
            ),
        )),
        Err(error) if speaker_busy(&error) => Err(TransitionFailure::Busy),
        Err(error) => Err(TransitionFailure::Internal(error.to_string())),
    }
}

async fn pair_accept(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    pair_transition(&root, body, true, locale)
}
async fn pair_dismiss(
    State(root): State<PathBuf>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let body = curation_body(&body);
    pair_transition(&root, body, false, locale)
}
fn pair_transition(root: &Path, body: Value, accept: bool, locale: &str) -> Response {
    // This merges candidate anchors only; it never selects or writes an active speaker identity.
    let (_, a, b) = match pair_fields(&body) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    let key = pair_key(&a, &b);
    let candidate = match pair_store::load_candidates(root)
        .map_err(|error| error.to_string())
        .map(|rows| {
            rows.into_iter()
                .find(|row| row.get("key").and_then(Value::as_str) == Some(key.as_str()))
        }) {
        Ok(Some(value)) => value,
        Ok(None) => {
            return result_error(
                "speaker_candidate_pair",
                key,
                &text(
                    locale,
                    "journal.window.facets.curation.response.candidate.absent",
                ),
            );
        }
        Err(error) => return internal(error),
    };
    let status = string(&candidate, "status");
    if accept && status == "accepted" {
        return Json(json!({"status":"already_accepted","kind":"speaker_candidate_pair","key":key,"candidate":candidate})).into_response();
    }
    if !accept && status == "dismissed" {
        return Json(json!({"status":"already_dismissed","kind":"speaker_candidate_pair","key":key,"candidate":candidate})).into_response();
    }
    if status != "open" {
        return result_error(
            "speaker_candidate_pair",
            key,
            &strings(
                locale,
                if accept {
                    "journal.window.facets.curation.response.candidate.accept.status"
                } else {
                    "journal.window.facets.curation.response.candidate.dismiss.status"
                },
                [("status", &status)],
            ),
        );
    }
    if accept {
        let merged =
            match CandidateTracker::new(root).merge_candidate_pair_localized(&a, &b, locale) {
                Ok(value) => value,
                Err(error) if error.to_string().contains("timed out") => return busy(SPEAKER_BUSY),
                Err(error) => return internal(error.to_string()),
            };
        if merged["status"] != "merged" {
            return result_error(
                "speaker_candidate_pair",
                key,
                merged["error"].as_str().unwrap_or(&text(
                    locale,
                    "journal.window.facets.curation.response.pair.already.merged",
                )),
            );
        }
        match pair_store::accept_candidate(root, &a, &b) {
            Ok(Some(row)) => Json(json!({"status":"accepted","kind":"speaker_candidate_pair","key":key,"merge":merged,"candidate":row})).into_response(),
            Ok(None) => result_error("speaker_candidate_pair", key, &text(locale, "journal.window.facets.curation.response.candidate.absent")),
            Err(error) => internal(error.to_string()),
        }
    } else {
        match pair_store::dismiss_candidate(root,&a,&b){Ok(Some(row))=>Json(json!({"status":"dismissed","kind":"speaker_candidate_pair","key":key,"candidate":row})).into_response(),Ok(None)=>result_error("speaker_candidate_pair",key,&text(locale, "journal.window.facets.curation.response.candidate.absent")),Err(error)=>internal(error.to_string())}
    }
}

type FieldResult<T> = Result<T, Box<Response>>;

fn entity_fields(body: &Value) -> FieldResult<(String, String, String)> {
    required(body, "facet").and_then(|facet| {
        Ok((
            facet,
            required(body, "source_slug")?,
            required(body, "target_slug")?,
        ))
    })
}
fn speaker_fields(body: &Value) -> FieldResult<(String, String, String)> {
    let key = required(body, "key")?;
    let source = required(body, "source_id")?;
    let target = required(body, "target_id")?;
    if key != speaker_key(&source, &target) {
        return Err(Box::new(invalid(http::Detail::catalog(
            "journal.window.facets.curation.response.error.detail.key.does.not.match.source.id",
        ))));
    }
    Ok((key, source, target))
}
fn pair_fields(body: &Value) -> FieldResult<(String, String, String)> {
    let key = required(body, "key")?;
    let a = required(body, "anchor_a")?;
    let b = required(body, "anchor_b")?;
    if key != pair_key(&a, &b) {
        return Err(Box::new(invalid(http::Detail::catalog(
            "journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a",
        ))));
    }
    Ok((key, a, b))
}
fn required(body: &Value, field: &str) -> FieldResult<String> {
    body.get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| Box::new(missing(field)))
}
fn curation_body(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes)
        .ok()
        .filter(Value::is_object)
        .unwrap_or_else(|| Value::Object(Map::new()))
}
fn entity_candidate(
    root: &Path,
    facet: &str,
    source: &str,
    target: &str,
) -> Result<Option<Value>, String> {
    load_merge_candidates(root, Some(facet), None)
        .map_err(|error| error.to_string())
        .map(|rows| {
            rows.into_iter().find(|row| {
                string(row, "source_slug") == source && string(row, "target_slug") == target
            })
        })
}
fn find_speaker(root: &Path, source: &str, target: &str) -> Result<Option<Value>, String> {
    speaker_store::load_candidates(root)
        .map_err(|error| error.to_string())
        .map(|rows| {
            rows.into_iter().find(|row| {
                speaker_key(&string(row, "source_id"), &string(row, "target_id"))
                    == speaker_key(source, target)
                    && string(row, "source_id") == source
                    && string(row, "target_id") == target
            })
        })
}
fn entity_key(facet: &str, source: &str, target: &str) -> String {
    format!("{facet}|{source}|{target}")
}

/// A suggested merge keeps the merged name as an alias, as a manual merge,
/// a speaker merge and a connected agent's same-person answer do.
const KEEP_SOURCE_NAME: EntityMergeOptions = EntityMergeOptions {
    keep_source_as_aka: true,
};

enum TransitionFailure {
    Busy,
    Internal(String),
}

fn unresolved_voiceprint_encoder() -> EncoderIdentity {
    EncoderIdentity {
        id: "unresolved".to_owned(),
        sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_owned(),
        width: 256,
    }
}

fn merge_report_value(report: &solstone_core_entity::EntityMergeReport) -> Value {
    json!({
        "merge_id": report.merge_id,
        "source_id": report.source_id,
        "target_id": report.target_id,
        "completed_phases": report.completed_phases,
        "aliases_added": report.aliases_added,
        "emails_added": report.emails_added,
    })
}

fn merge_id(candidate: &Value) -> Option<&str> {
    candidate
        .get("merge_id")
        .and_then(Value::as_str)
        .filter(|merge_id| !merge_id.is_empty())
}

fn merge_busy(error: &EntityMergeError) -> bool {
    matches!(
        error,
        EntityMergeError::Write(EntityWriteError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(LockError::Timeout(_))
        )) | EntityMergeError::Write(EntityWriteError::AmbiguityLock(LockError::Timeout(_)))
    )
}

fn entity_busy(error: &EntityReviewCandidateError) -> bool {
    matches!(
        error,
        EntityReviewCandidateError::Lock(LockError::Timeout(_))
            | EntityReviewCandidateError::TrustLock(
                solstone_core_entity::EntityTrustLockError::Lock(LockError::Timeout(_))
            )
    )
}

fn speaker_busy(error: &speaker_store::SpeakerReviewCandidateError) -> bool {
    matches!(
        error,
        speaker_store::SpeakerReviewCandidateError::Lock(LockError::Timeout(_))
            | speaker_store::SpeakerReviewCandidateError::Trust(
                solstone_core_entity::EntityTrustLockError::Lock(LockError::Timeout(_))
            )
    )
}

fn result_response(result: Value) -> Response {
    if result.get("status").and_then(Value::as_str) == Some("error") {
        (StatusCode::BAD_REQUEST, Json(result)).into_response()
    } else {
        Json(result).into_response()
    }
}

fn result_error_value(kind: &str, key: String, error: &str) -> Value {
    json!({"status":"error","kind":kind,"key":key,"error":error})
}

fn success_status(result: &Value, accept: bool) -> bool {
    matches!(
        (accept, result.get("status").and_then(Value::as_str)),
        (true, Some("accepted" | "already_accepted"))
            | (false, Some("dismissed" | "already_dismissed"))
    )
}

fn batch_item_result(
    facet: &str,
    source: &str,
    target: &str,
    result: Value,
    _accept: bool,
) -> Value {
    let status = result
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut item = Map::from_iter([
        ("facet".to_owned(), Value::String(facet.to_owned())),
        ("source_slug".to_owned(), Value::String(source.to_owned())),
        ("target_slug".to_owned(), Value::String(target.to_owned())),
        ("status".to_owned(), Value::String(status.to_owned())),
        (
            "error".to_owned(),
            result.get("error").cloned().unwrap_or(Value::Null),
        ),
    ]);
    if (status == "accepted" || status == "already_accepted")
        && let Some(merge_id) = result.get("merge_id")
    {
        item.insert("merge_id".to_owned(), merge_id.clone());
    }
    if result.get("operation_state").and_then(Value::as_str) == Some("repair_required") {
        for field in [
            "operation_state",
            "mutation_applied",
            "source_state",
            "target_state",
            "safe_remediation",
        ] {
            if let Some(value) = result.get(field) {
                item.insert(field.to_owned(), value.clone());
            }
        }
    }
    Value::Object(item)
}

fn missing(field: &str) -> Response {
    http::error(
        "missing_required_field",
        "journal.window.facets.curation.response.error.message.a.required.field.is.missing",
        http::Detail::with_arg(
            "journal.window.facets.curation.response.detail.missing.field",
            "field_name",
            field.to_string(),
        ),
        StatusCode::BAD_REQUEST,
    )
}
fn invalid(detail: http::Detail) -> Response {
    http::error(
        "invalid_request_value",
        "journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t",
        detail,
        StatusCode::BAD_REQUEST,
    )
}
fn busy(detail_id: &'static str) -> Response {
    http::error(
        "entity_busy",
        "journal.window.facets.curation.response.error.message.the.entity.operation.is.busy",
        http::Detail::catalog(detail_id),
        StatusCode::SERVICE_UNAVAILABLE,
    )
}
fn internal(detail: String) -> Response {
    http::error(
        "entity_operation_failed",
        "journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be",
        detail.into(),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}
fn result_error(kind: &str, key: String, error: &str) -> Response {
    result_response(result_error_value(kind, key, error))
}

fn corrupt_config(root: &Path) -> Option<Response> {
    let path = root.join("config/journal.json");
    std::fs::read_to_string(&path)
        .ok()
        .filter(|contents| serde_json::from_str::<Value>(contents).is_err())
        .map(|_| {
            http::error(
                "corrupt_config",
                "journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read",
                http::Detail::with_arg("journal.window.facets.curation.response.detail.unreadable.settings", "settings_path", path.display().to_string()),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    use super::*;
    use solstone_core_speaker_resolve::keep_separate;

    /// The day the tests' journals are read on.
    const TODAY: Date = jiff::civil::date(2026, 4, 1);

    fn routes(root: PathBuf) -> Router {
        super::routes(
            root,
            Clock::new(|| {
                solstone_core_time::parse_rfc3339("2026-04-01T12:00:00Z").expect("fixed clock")
            }),
        )
    }

    fn load_state(root: &Path, locale: &str, query: &StateQuery) -> Result<Value, String> {
        super::load_state(root, TODAY, locale, query)
    }

    fn to_review_count(root: &Path) -> usize {
        super::to_review_count(root, TODAY)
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

    #[tokio::test]
    async fn demo_journal_fixture_serves_open_facet_candidates() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/journal");
        let copy = tempfile::tempdir().expect("temporary journal");
        copy_tree(&source, copy.path());
        let response = routes(copy.path().to_path_buf())
            .oneshot(
                Request::get("/app/curation/api/state")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        let items = body["facet_items"].as_array().expect("facet_items array");
        assert!(!items.is_empty(), "{body}");
    }
    // Falsified by paging entity rows one by one: a pair whose facets arrive on
    // two rows would show on one page with half its facets, and accepting it
    // would leave the other facet's suggestion behind.
    #[test]
    fn entity_pages_never_split_a_pair_and_count_pairs() {
        let row = |source: &str, target: &str, facet: &str| json!({"source_slug": source, "target_slug": target, "facet": facet});
        let items = vec![
            row("a", "b", "work"),
            row("c", "d", "work"),
            row("a", "b", "home"),
            row("e", "f", "work"),
        ];
        let (first, total) = page_of("entity_items", &items, 0, 1);
        assert_eq!(total, 3);
        assert_eq!(first, vec![items[0].clone(), items[2].clone()]);
        let (second, _) = page_of("entity_items", &items, 1, 2);
        assert_eq!(second, vec![items[1].clone(), items[3].clone()]);
        let (past_end, _) = page_of("entity_items", &items, 3, 2);
        assert!(past_end.is_empty());
    }

    #[test]
    fn first_pages_cut_each_paged_list_and_report_its_full_size() {
        let many = |n: usize| (0..n).map(|i| json!({"key": i})).collect::<Vec<_>>();
        let state = json!({
            "facet_items": many(3),
            "entity_items": [],
            "ambiguity_items": many(5),
            "ambiguity_groups": many(5),
            "set_aside_items": many(7),
            "speaker_items": many(3),
            "speaker_candidate_pair_items": many(1),
        });
        let paged = first_pages(state.clone(), Some(2));
        assert_eq!(paged["facet_items"], state["facet_items"]);
        assert_eq!(paged["speaker_items"], state["speaker_items"]);
        assert_eq!(paged["ambiguity_groups"].as_array().unwrap().len(), 2);
        assert_eq!(paged["set_aside_items"].as_array().unwrap().len(), 2);
        assert_eq!(
            paged["speaker_candidate_pair_items"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(paged["ambiguity_items"], json!([]));
        assert_eq!(
            paged["totals"],
            json!({"entity": 0, "ambiguity": 5, "set_aside": 7, "pair": 1})
        );
        assert_eq!(paged["limit"], json!(2));
        assert_eq!(
            first_pages(state.clone(), Some(100_000))["limit"],
            json!(STATE_PAGE_MAX)
        );

        let more = group_page(state.clone(), "set_aside", 2, Some(4)).expect("group page");
        assert_eq!(more["items"], json!(many(7)[2..6]));
        assert_eq!(more["total"], json!(7));
        assert!(group_page(state, "facet", 0, None).is_none());
    }

    #[tokio::test]
    async fn unpaged_state_is_unchanged_and_paged_state_is_opt_in() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/journal");
        let copy = tempfile::tempdir().expect("temporary journal");
        copy_tree(&source, copy.path());
        let get = |uri: &'static str| {
            let router = routes(copy.path().to_path_buf());
            async move {
                let response = router
                    .oneshot(Request::get(uri).body(Body::empty()).expect("request"))
                    .await
                    .expect("response");
                let status = response.status();
                let body: Value = serde_json::from_slice(
                    &to_bytes(response.into_body(), usize::MAX)
                        .await
                        .expect("body"),
                )
                .expect("JSON");
                (status, body)
            }
        };
        let (status, full) = get("/app/curation/api/state").await;
        assert_eq!(status, StatusCode::OK);
        assert!(full.get("totals").is_none());
        let (status, paged) = get("/app/curation/api/state?limit=1").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(paged["limit"], json!(1));
        assert_eq!(paged["facet_items"], full["facet_items"]);
        let (status, _) = get("/app/curation/api/state?group=facet").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    // Falsified by leaving the groups in the order of their matches' ids: the
    // page shows the first twenty, and those would be the start of the alphabet.
    #[test]
    fn names_to_clarify_come_strongest_first_and_keep_their_order_between_pages() {
        let root = crate::test_support::phase_root("populated");
        let path = root.path().join("entities/ambiguities.jsonl");
        let one: Value =
            serde_json::from_str(fs::read_to_string(&path).expect("rows").trim()).expect("row");
        let rows = [
            ("ann", vec!["a-match"], 1),
            ("bob", vec!["b-match"], 3),
            ("cat", vec!["c-match"], 2),
            // Two names with one match count together.
            ("kat", vec!["c-match"], 2),
            ("dan", vec!["d-match", "e-match"], 3),
        ]
        .map(|(name, matches, times)| {
            let mut row = one.clone();
            row["ambiguity_id"] = json!(solstone_core_entity::ambiguity_id(&format!(
                "facet:work|{name}"
            )));
            row["normalized_query"] = json!(name);
            row["occurrence_count"] = json!(times);
            row["ranked_candidates"] = matches
                .iter()
                .map(|id| json!({"id": id, "name": id, "score": 0.6, "tier": 5}))
                .collect();
            format!("{row}\n")
        });
        crate::test_support::write(&path, &rows.concat());
        let keys = |list: &Value| {
            list.as_array()
                .expect("groups")
                .iter()
                .map(|group| group["key"].as_str().expect("key").to_owned())
                .collect::<Vec<_>>()
        };
        let state = load_state(
            root.path(),
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state");
        let whole = keys(&state["ambiguity_groups"]);
        assert_eq!(
            whole,
            ["c-match", "b-match", "d-match e-match", "a-match"],
            "{:?}",
            state["ambiguity_groups"]
        );
        let paged = (0..4)
            .flat_map(|offset| {
                let page = group_page(state.clone(), "ambiguity", offset, Some(1)).expect("page");
                keys(&page["items"])
            })
            .collect::<Vec<_>>();
        assert_eq!(paged, whole);
    }

    #[test]
    fn a_group_asks_about_the_names_closest_to_their_match_first() {
        let root = crate::test_support::phase_root("populated");
        let path = root.path().join("entities/ambiguities.jsonl");
        let one: Value =
            serde_json::from_str(fs::read_to_string(&path).expect("rows").trim()).expect("row");
        let rows = [("far", 0.41), ("near", 0.93), ("between", 0.6)].map(|(name, score)| {
            let mut row = one.clone();
            row["ambiguity_id"] = json!(solstone_core_entity::ambiguity_id(&format!(
                "facet:work|{name}"
            )));
            row["normalized_query"] = json!(name);
            row["ranked_candidates"] =
                json!([{"id": "a-match", "name": "a-match", "score": score, "tier": 5}]);
            format!("{row}\n")
        });
        crate::test_support::write(&path, &rows.concat());
        let state = load_state(
            root.path(),
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state");
        let names: Vec<_> = state["ambiguity_groups"][0]["members"]
            .as_array()
            .expect("names")
            .iter()
            .map(|member| member["normalized_query"].as_str().expect("name"))
            .collect();
        assert_eq!(names, ["near", "between", "far"]);
    }

    #[test]
    fn a_speaker_choice_is_checked_in_the_folder_its_id_resolves_to() {
        let root = crate::test_support::phase_root("populated");
        let person = json!({"id":"alex","type":"Person"});
        let company = json!({"id":"alex","type":"Company"});
        let blocked = json!({"id":"alex","type":"Person","blocked":true});
        for (first, last, count) in [
            (&person, &person, 1),
            (&blocked, &person, 0),
            (&person, &blocked, 1),
            (&company, &person, 0),
            (&person, &company, 1),
        ] {
            for (dir, row) in [("a", first), ("z", last)] {
                crate::test_support::write(
                    &root.path().join("entities").join(dir).join("entity.json"),
                    &row.to_string(),
                );
            }
            let mut groups = json!([{
                "members": [{"ambiguity_id":"a","scope":{"kind":"journal"},
                    "origins":[{"lane":"talent.speaker_attribution"}]}],
                "candidates": [{"id":"alex"}]
            }]);
            prepare_candidates(root.path(), &mut groups);
            assert_eq!(groups[0]["candidates"].as_array().unwrap().len(), count);
        }
    }

    #[test]
    fn a_choice_keeps_its_type_when_its_folder_has_another_name() {
        let root = crate::test_support::phase_root("populated");
        let entities = root.path().join("entities");
        for (dir, record) in [
            ("first_name", r#"{"id":"alex","type":"Company"}"#),
            ("damaged", "{broken"),
        ] {
            crate::test_support::write(&entities.join(dir).join("entity.json"), record);
        }
        let mut groups = json!([{
            "members": [{"ambiguity_id":"a","scope":{"kind":"journal"}}],
            "candidates": [{"id":"alex"},{"id":"missing"}]
        }]);
        prepare_candidates(root.path(), &mut groups);
        assert_eq!(
            groups[0]["candidates"],
            json!([{"id":"alex","type":"Company"}, {"id":"missing"}])
        );
    }

    #[test]
    fn name_choices_follow_the_facet_and_speaker_requirement_of_each_member() {
        let root = crate::test_support::phase_root("populated");
        let root = root.path();
        for (dir, id) in [("kept", "jordan-vance"), ("old", "jordan-vancey")] {
            solstone_core_facets::save_facet_entity_link(root, "work", dir, id, &Map::new())
                .unwrap();
        }
        solstone_core_facets::set_facet_entity_link_detached(root, "work", "old", true, None)
            .unwrap();
        crate::test_support::write(
            &root.join("entities/jordan-vancey/entity.json"),
            r#"{"id":"jordan-vancey","type":"Company"}"#,
        );
        let mut groups = json!([{
            "members": [
                {"ambiguity_id":"a","scope":{"kind":"facet","facet":"work"}},
                {"ambiguity_id":"b","scope":{"kind":"journal"},"origins":[{"lane":"apps.speakers.attribution"}]},
                {"ambiguity_id":"c","scope":{"kind":"journal"}}
            ],
            "candidates": [{"id":"jordan-vance"},{"id":"jordan-vancey"},{"id":"missing"}]
        }]);
        prepare_candidates(root, &mut groups);
        assert_eq!(
            groups[0]["candidates"],
            json!([
                {"id":"jordan-vance","type":"Person"},
                {"id":"jordan-vancey","type":"Company","excluded_members":["a","b"]}
            ])
        );
    }

    #[tokio::test]
    async fn a_name_to_clarify_carries_the_type_its_match_is_recorded_with() {
        let root = crate::test_support::phase_root("populated");
        crate::test_support::write(
            &root.path().join("entities/jordan-vance/entity.json"),
            r#"{"id":"jordan-vance","name":"Jordan Vance","type":"Person"}"#,
        );
        for id in ["jordan-vance", "jordan-vancey"] {
            solstone_core_facets::save_facet_entity_link(root.path(), "work", id, id, &Map::new())
                .unwrap();
        }
        for (record, second, keep) in [
            (
                r#"{"id":"jordan-vancey","type":"Company"}"#,
                json!("Company"),
                true,
            ),
            (r#"{"id":"jordan-vancey"}"#, Value::Null, true),
            (
                r#"{"id":"someone-else","type":"Person"}"#,
                Value::Null,
                false,
            ),
            (
                r#"{"id":"jordan-vancey","blocked":true}"#,
                Value::Null,
                false,
            ),
            ("not json", Value::Null, true),
        ] {
            crate::test_support::write(
                &root.path().join("entities/jordan-vancey/entity.json"),
                record,
            );
            for (uri, groups) in [
                (
                    "/app/curation/api/state?limit=20&owner_view=true",
                    "/ambiguity_groups",
                ),
                (
                    "/app/curation/api/state?group=ambiguity&limit=20&owner_view=true",
                    "/items",
                ),
            ] {
                let response = routes(root.path().to_path_buf())
                    .oneshot(Request::get(uri).body(Body::empty()).expect("request"))
                    .await
                    .expect("response");
                let bytes = to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body");
                let body: Value = serde_json::from_slice(&bytes).expect("JSON");
                let group = &body.pointer(groups).expect("groups")[0];
                let candidates = &group["candidates"];
                let ids: Vec<_> = candidates
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|candidate| candidate["id"].clone())
                    .collect();
                let all = json!(["jordan-vance", "jordan-vancey"]);
                assert_eq!(group["candidate_ids"], all);
                let expected = if keep { all } else { json!(["jordan-vance"]) };
                assert_eq!(json!(ids), expected, "{uri} {record}");
                assert_eq!(candidates[0]["type"], "Person", "{uri} {record}");
                assert_eq!(candidates[1]["type"], second, "{uri} {record}");
            }
        }
    }

    #[test]
    fn entity_evidence_uses_the_degraded_no_neighborhood_branch() {
        let row = json!({"facet":"work","source_slug":"a","target_slug":"b","evidence":{"detection_count":3}});
        let evidence = entity_item(row)["evidence"].clone();
        assert!(evidence.get("shared_neighbors").is_none());
        assert!(evidence.get("neighborhood_similarity").is_none());
    }

    // G2-35: curation must resolve an existing facet's declared title the
    // same way thinking's runs facet filter does, not show the raw slug.
    // A facet with no declaration at all (never created, only referenced by
    // a stale candidate row) still needs a value, so it falls back to the
    // slug rather than panicking or being dropped from the map.
    #[test]
    fn facet_titles_resolves_declared_titles_and_falls_back_to_the_slug() {
        let root = crate::test_support::phase_root("established_empty");
        solstone_core_facets::create_facet(
            root.path(),
            "solpbc",
            "sol pbc",
            "",
            "#000000",
            "",
            None,
        )
        .expect("create facet");

        let titles = facet_titles(root.path());

        assert_eq!(
            titles.get("solpbc"),
            Some(&Value::String("sol pbc".to_owned()))
        );
        assert!(
            titles.get("never-declared").is_none(),
            "a facet with no declaration on disk is not fabricated into the map"
        );
    }

    // G2-B05: a dismissed ambiguity leaves the queue because this list filters
    // to status == "open" -- the same filter the three sibling groups use. The
    // owner's "none of these" is durable and the card does not come back.
    #[test]
    fn a_dismissed_ambiguity_leaves_the_curation_list() {
        let root = crate::test_support::phase_root("populated");
        let before = load_state(
            root.path(),
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state");
        let ambiguity_id = before["ambiguity_items"][0]["key"]
            .as_str()
            .expect("one seeded ambiguity")
            .to_owned();
        assert_eq!(
            before["ambiguity_items"].as_array().expect("items").len(),
            1
        );
        assert!(
            before["copy"]["CUR_AMBIGUITY_DISMISS_ACTION"] == "none of these",
            "the dismiss action ships in the served copy payload"
        );

        solstone_core_entity::dismiss_ambiguity(root.path(), &ambiguity_id)
            .expect("dismiss")
            .expect("row exists");

        let after = load_state(
            root.path(),
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state");
        assert!(
            after["ambiguity_items"]
                .as_array()
                .expect("items")
                .is_empty()
        );
        assert_eq!(
            read_ambiguities(root.path(), MalformedPolicy::Raise).expect("rows")[0]["status"],
            "dismissed",
            "the row is still on disk, carrying the owner's no"
        );
    }

    #[tokio::test]
    async fn malformed_curation_body_reaches_missing_field_validation() {
        let root = crate::test_support::phase_root("established_empty");
        for body in [Body::empty(), Body::from("not json")] {
            let response = routes(root.path().to_path_buf())
                .oneshot(
                    Request::post("/app/curation/api/entity/accept")
                        .body(body)
                        .expect("request"),
                )
                .await
                .expect("response");
            let body: Value = serde_json::from_slice(
                &axum::body::to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body"),
            )
            .expect("json");
            assert_eq!(body["reason_code"], "missing_required_field");
            assert_eq!(body["detail"], "Missing facet");
        }
    }

    fn mergeable_entity_root() -> tempfile::TempDir {
        let root = crate::test_support::phase_root("established_empty");
        crate::test_support::write(
            &root.path().join("entities/review-candidates.jsonl"),
            "{\"facet\":\"work\",\"source_slug\":\"source\",\"target_slug\":\"target\",\"status\":\"open\",\"evidence\":{\"detection_count\":1}}\n",
        );
        solstone_core_entity::save_entity_identity(
            root.path(),
            "source",
            &json!({"id":"source","name":"Source","aka":["Source Alias"],"emails":[]}),
            None,
        )
        .expect("source identity");
        solstone_core_entity::save_entity_identity(
            root.path(),
            "target",
            &json!({"id":"target","name":"Target","aka":[],"emails":[]}),
            None,
        )
        .expect("target identity");
        root
    }

    async fn post_json(router: Router, path: &str, body: Value) -> Value {
        let response = router
            .oneshot(
                Request::post(path)
                    .body(Body::from(body.to_string()))
                    .expect("request"),
            )
            .await
            .expect("response");
        serde_json::from_slice(
            &axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("json response")
    }

    #[tokio::test]
    async fn entity_accept_commits_the_merge_before_accepting_the_candidate() {
        let root = mergeable_entity_root();
        let response = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept",
            json!({"facet":"work","source_slug":"source","target_slug":"target"}),
        )
        .await;

        assert_eq!(response["status"], "accepted");
        assert!(response["merge_id"].is_string());
        assert_eq!(response["candidate"]["merge_id"], response["merge_id"]);
        assert!(response.get("undo").is_none());
        let target = solstone_core_entity::read_entity_identity(root.path(), "target")
            .expect("target identity")
            .expect("target exists");
        assert!(
            target.value()["aka"]
                .as_array()
                .expect("aliases")
                .contains(&Value::String("Source Alias".to_owned()))
        );
    }

    #[tokio::test]
    async fn a_suggested_merge_keeps_the_merged_name_in_its_preview_and_its_commit() {
        let root = mergeable_entity_root();
        let pair = json!({"facet":"work","source_slug":"source","target_slug":"target"});
        let preview = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/preview",
            pair.clone(),
        )
        .await;
        assert_eq!(preview["status"], "preview", "{preview}");
        // The source's alias and its name.
        assert_eq!(preview["preview"]["akas_added"], 2);
        let accepted = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept",
            pair,
        )
        .await;
        assert_eq!(accepted["status"], "accepted", "{accepted}");
        assert_eq!(accepted["merge"]["aliases_added"], 2);
        let target = solstone_core_entity::read_entity_identity(root.path(), "target")
            .expect("target identity")
            .expect("target exists");
        let akas = target.value()["aka"].as_array().expect("aliases");
        assert!(akas.contains(&json!("Source")), "{akas:?}");
        assert!(akas.contains(&json!("Source Alias")), "{akas:?}");
    }

    /// A pair found across facets carries the facet of one of its entities,
    /// and the review's preview, merge and keep-separate all take that row.
    #[tokio::test]
    async fn a_discovered_cross_facet_pair_previews_merges_and_keeps_separate() {
        let root = crate::test_support::phase_root("established_empty");
        for (id, name) in [
            ("ann_lee", "Ann Lee"),
            ("lee_ann", "Lee Ann"),
            ("cal", "Cal"),
            ("calvin", "Calvin"),
        ] {
            solstone_core_entity::save_entity_identity(
                root.path(),
                id,
                &json!({"id":id,"name":name,"type":"Person","aka":[],"emails":[]}),
                None,
            )
            .expect("identity");
        }
        let found = |source: &str, source_name: &str, target: &str, target_name: &str| {
            solstone_core_entity::DiscoveredMergeCandidate {
                facet: "home".to_owned(),
                source: source_name.to_owned(),
                source_slug: source.to_owned(),
                target: target_name.to_owned(),
                target_slug: target.to_owned(),
                basis: "name-variant".to_owned(),
                summary: String::new(),
            }
        };
        solstone_core_entity::record_discovered_merge_candidates(
            root.path(),
            "20260515",
            &[
                found("lee_ann", "Lee Ann", "ann_lee", "Ann Lee"),
                found("cal", "Cal", "calvin", "Calvin"),
            ],
        )
        .expect("discovered rows");

        let merge = json!({"facet":"home","source_slug":"lee_ann","target_slug":"ann_lee"});
        let preview = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/preview",
            merge.clone(),
        )
        .await;
        assert_eq!(preview["status"], "preview", "{preview}");
        assert_eq!(preview["preview"]["akas_added"], 1);
        let accepted = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept-batch",
            json!({"items":[merge]}),
        )
        .await;
        assert_eq!(accepted["accepted"], 1, "{accepted}");
        let target = solstone_core_entity::read_entity_identity(root.path(), "ann_lee")
            .expect("target identity")
            .expect("target exists");
        assert!(
            target.value()["aka"]
                .as_array()
                .expect("aliases")
                .contains(&json!("Lee Ann"))
        );

        let kept = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/dismiss-batch",
            json!({"items":[{"facet":"home","source_slug":"cal","target_slug":"calvin"}]}),
        )
        .await;
        assert_eq!(kept["results"][0]["status"], "dismissed", "{kept}");
        let statuses = solstone_core_entity::load_merge_candidates(root.path(), None, None)
            .expect("candidates")
            .into_iter()
            .map(|row| (string(&row, "source_slug"), string(&row, "status")))
            .collect::<Vec<_>>();
        assert_eq!(
            statuses,
            [
                ("lee_ann".to_owned(), "accepted".to_owned()),
                ("cal".to_owned(), "dismissed".to_owned()),
            ]
        );
    }

    #[tokio::test]
    async fn entity_batch_preserves_accepted_and_already_accepted_merge_details() {
        let root = mergeable_entity_root();
        let body =
            json!({"items":[{"facet":"work","source_slug":"source","target_slug":"target"}]});
        let accepted = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept-batch",
            body.clone(),
        )
        .await;
        assert_eq!(accepted["accepted"], 1);
        assert_eq!(accepted["failed"], 0);
        assert_eq!(accepted["results"][0]["status"], "accepted");
        assert!(accepted["results"][0]["merge_id"].is_string());
        assert!(accepted["results"][0].get("undo").is_none());

        let already_accepted = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept-batch",
            body,
        )
        .await;
        assert_eq!(already_accepted["accepted"], 1);
        assert_eq!(already_accepted["failed"], 0);
        assert_eq!(already_accepted["results"][0]["status"], "already_accepted");
        assert_eq!(
            already_accepted["results"][0]["merge_id"],
            accepted["results"][0]["merge_id"]
        );
        assert!(already_accepted["results"][0].get("undo").is_none());
    }

    /// G2-26: the same source/target pair, surfaced under two different
    /// facets, must not each try to commit their own merge — the second
    /// commit would fail because the source entity is already gone.
    #[tokio::test]
    async fn entity_batch_adopts_a_shared_merge_for_a_duplicate_pair_across_facets() {
        let root = crate::test_support::phase_root("established_empty");
        crate::test_support::write(
            &root.path().join("entities/review-candidates.jsonl"),
            "{\"facet\":\"awareness\",\"source_slug\":\"source\",\"target_slug\":\"target\",\"status\":\"open\",\"evidence\":{\"detection_count\":1}}\n\
             {\"facet\":\"solpbc\",\"source_slug\":\"source\",\"target_slug\":\"target\",\"status\":\"open\",\"evidence\":{\"detection_count\":1}}\n",
        );
        solstone_core_entity::save_entity_identity(
            root.path(),
            "source",
            &json!({"id":"source","name":"Source","aka":["Source Alias"],"emails":[]}),
            None,
        )
        .expect("source identity");
        solstone_core_entity::save_entity_identity(
            root.path(),
            "target",
            &json!({"id":"target","name":"Target","aka":[],"emails":[]}),
            None,
        )
        .expect("target identity");

        let body = json!({"items":[
            {"facet":"awareness","source_slug":"source","target_slug":"target"},
            {"facet":"solpbc","source_slug":"source","target_slug":"target"},
        ]});
        let response = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept-batch",
            body,
        )
        .await;

        assert_eq!(
            response["accepted"], 2,
            "both facet rows resolve: {response}"
        );
        assert_eq!(response["failed"], 0);
        assert_eq!(response["results"][0]["status"], "accepted");
        assert_eq!(response["results"][1]["status"], "already_accepted");
        let first_merge_id = response["results"][0]["merge_id"].clone();
        assert!(first_merge_id.is_string());
        assert_eq!(
            response["results"][1]["merge_id"], first_merge_id,
            "the second facet row adopts the first merge rather than re-committing it"
        );
        assert!(response["results"][1].get("undo").is_none());

        // The merge itself only ran once: the alias was added exactly once,
        // not duplicated by a second commit attempt.
        let target = solstone_core_entity::read_entity_identity(root.path(), "target")
            .expect("target identity")
            .expect("target exists");
        let akas = target.value()["aka"].as_array().expect("aliases");
        assert_eq!(
            akas.iter().filter(|value| *value == "Source Alias").count(),
            1
        );
    }

    /// An open row for a pair an earlier accept merged is accepted with the
    /// merge the record holds now.
    #[tokio::test]
    async fn entity_batch_accepts_a_pairs_other_row_with_the_merge_that_stands() {
        // The other row is accepted with the merge that stands for the pair
        // now, or, with the source back, merged again.
        for (recorded, source_back, expected) in [
            ("em_old", false, Some("em_old")),
            ("em_other", false, Some("em_other")),
            ("em_old", true, None),
        ] {
            let root = crate::test_support::phase_root("established_empty");
            crate::test_support::write(
                &root.path().join("entities/review-candidates.jsonl"),
                "{\"facet\":\"awareness\",\"source_slug\":\"source\",\"target_slug\":\"target\",\"status\":\"accepted\",\"merge_id\":\"em_old\",\"evidence\":{\"detection_count\":1}}\n\
                 {\"facet\":\"solpbc\",\"source_slug\":\"source\",\"target_slug\":\"target\",\"status\":\"open\",\"evidence\":{\"detection_count\":1}}\n",
            );
            crate::test_support::write(
                &root.path().join("entities/retired.json"),
                &json!({"ids":{"source":{"state":"merged","dir":"source","successor":"target","merge_id":recorded}}}).to_string(),
            );
            solstone_core_entity::save_entity_identity(
                root.path(),
                "target",
                &json!({"id":"target","name":"Target","aka":[],"emails":[]}),
                None,
            )
            .expect("target identity");
            if source_back {
                crate::test_support::write(
                    &root.path().join("entities/source/entity.json"),
                    "{\"id\":\"source\",\"name\":\"Source\"}",
                );
            }

            let body = json!({"items":[
                {"facet":"awareness","source_slug":"source","target_slug":"target"},
                {"facet":"solpbc","source_slug":"source","target_slug":"target"},
            ]});
            let response = post_json(
                routes(root.path().to_path_buf()),
                "/app/curation/api/entity/accept-batch",
                body,
            )
            .await;
            let case = format!("recorded {recorded}, source back {source_back}: {response}");
            assert_eq!(
                response["results"][0]["status"], "already_accepted",
                "{case}"
            );
            assert_eq!(response["results"][1]["status"], "accepted", "{case}");
            let merge_id = response["results"][1]["merge_id"]
                .as_str()
                .unwrap_or_default();
            match expected {
                Some(expected) => assert_eq!(merge_id, expected, "{case}"),
                None => {
                    assert!(!merge_id.is_empty() && merge_id != recorded, "{case}");
                    assert!(!root.path().join("entities/source").exists(), "{case}");
                }
            }
        }
    }

    /// A row accepted before merges carried ids names no merge; the
    /// record then decides, and without it nothing is accepted.
    #[tokio::test]
    async fn entity_batch_adopts_a_legacy_accept_only_through_a_standing_merge() {
        for recorded in [true, false] {
            let root = crate::test_support::phase_root("established_empty");
            crate::test_support::write(
                &root.path().join("entities/review-candidates.jsonl"),
                "{\"facet\":\"awareness\",\"source_slug\":\"source\",\"target_slug\":\"target\",\"status\":\"accepted\",\"evidence\":{\"detection_count\":1}}\n\
                 {\"facet\":\"solpbc\",\"source_slug\":\"source\",\"target_slug\":\"target\",\"status\":\"open\",\"evidence\":{\"detection_count\":1}}\n",
            );
            if recorded {
                crate::test_support::write(
                    &root.path().join("entities/retired.json"),
                    &json!({"ids":{"source":{"state":"merged","dir":"source","successor":"target","merge_id":"em_old"}}}).to_string(),
                );
            }
            solstone_core_entity::save_entity_identity(
                root.path(),
                "target",
                &json!({"id":"target","name":"Target","aka":[],"emails":[]}),
                None,
            )
            .expect("target identity");

            let body = json!({"items":[
                {"facet":"awareness","source_slug":"source","target_slug":"target"},
                {"facet":"solpbc","source_slug":"source","target_slug":"target"},
            ]});
            let response = post_json(
                routes(root.path().to_path_buf()),
                "/app/curation/api/entity/accept-batch",
                body,
            )
            .await;
            let case = format!("recorded {recorded}: {response}");
            assert_eq!(
                response["results"][0]["status"], "already_accepted",
                "{case}"
            );
            if recorded {
                assert_eq!(response["results"][1]["status"], "accepted", "{case}");
                assert_eq!(response["results"][1]["merge_id"], "em_old", "{case}");
            } else {
                assert_eq!(response["results"][1]["status"], "error", "{case}");
                assert_eq!(
                    response["results"][1]["error"], "Source entity not found: source",
                    "{case}"
                );
                let rows = solstone_core_entity::load_merge_candidates(
                    root.path(),
                    Some("solpbc"),
                    Some("open"),
                )
                .expect("candidates");
                assert_eq!(rows.len(), 1, "{case}");
            }
        }
    }

    #[tokio::test]
    async fn a_person_and_what_became_a_place_are_not_merged() {
        let root = crate::test_support::phase_root("established_empty");
        crate::test_support::write(
            &root.path().join("entities/review-candidates.jsonl"),
            "{\"facet\":\"work\",\"source_slug\":\"austin\",\"target_slug\":\"austin_rivera\",\"status\":\"open\",\"evidence\":{\"detection_count\":1}}\n",
        );
        for (id, name, kind) in [
            ("austin", "Austin", "Place"),
            ("austin_rivera", "Austin Rivera", "Person"),
        ] {
            solstone_core_entity::save_entity_identity(
                root.path(),
                id,
                &json!({"id":id,"name":name,"type":kind}),
                None,
            )
            .expect("identity");
        }
        let rows = solstone_core_entity::load_merge_candidates(root.path(), None, None).unwrap();
        let map = read_identity_map(root.path()).unwrap();
        assert!(!open_entity_merge_row_is_live(root.path(), &map, &rows[0]));
        let answer = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept",
            json!({"facet":"work","source_slug":"austin","target_slug":"austin_rivera"}),
        )
        .await;
        assert_eq!(answer["status"], "error", "{answer}");
        crate::test_support::write(
            &root.path().join("speakers/review-candidates.jsonl"),
            "{\"source_id\":\"austin\",\"source_label\":\"Austin\",\"target_id\":\"austin_rivera\",\"target_label\":\"Austin Rivera\",\"status\":\"open\"}\n",
        );
        let answer = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/speaker/accept",
            json!({"key":"austin|austin_rivera","source_id":"austin","target_id":"austin_rivera"}),
        )
        .await;
        assert_eq!(answer["status"], "error", "{answer}");
        assert_eq!(read_identity_map(root.path()).unwrap(), map);

        // So it isn't offered, whichever of the two isn't a person any more.
        let offered = |id: &str, name: &str, kind: &str| {
            solstone_core_entity::save_entity_identity(
                root.path(),
                id,
                &json!({"id":id,"name":name,"type":kind}),
                None,
            )
            .expect("identity");
            let rows = speaker_store::load_candidates(root.path()).unwrap();
            visible_speakers(root.path(), rows).count()
        };
        for kind in ["Place", "Company", "Tool"] {
            assert_eq!(offered("austin", "Austin", kind), 0, "{kind}");
        }
        assert_eq!(offered("austin", "Austin", "Person"), 1);
        assert_eq!(offered("austin_rivera", "Austin Rivera", "Company"), 0);
        assert_eq!(offered("austin_rivera", "Austin Rivera", "Person"), 1);
    }

    /// A suggestion for a pair already merged elsewhere is accepted against
    /// the merge the record holds; no second merge is attempted.
    #[tokio::test]
    async fn accepting_a_pair_merged_elsewhere_accepts_the_standing_merge() {
        let root = crate::test_support::phase_root("established_empty");
        crate::test_support::write(
            &root.path().join("entities/review-candidates.jsonl"),
            "{\"facet\":\"work\",\"source_slug\":\"source\",\"target_slug\":\"target\",\"status\":\"open\",\"evidence\":{\"detection_count\":1}}\n\
             {\"facet\":\"work\",\"source_slug\":\"other\",\"target_slug\":\"target\",\"status\":\"open\",\"evidence\":{\"detection_count\":1}}\n",
        );
        crate::test_support::write(
            &root.path().join("speakers/review-candidates.jsonl"),
            "{\"source_id\":\"source\",\"source_label\":\"Src Person\",\"target_id\":\"target\",\"target_label\":\"Target\",\"status\":\"open\"}\n",
        );
        crate::test_support::write(
            &root.path().join("entities/retired.json"),
            &json!({"ids":{
                "source":{"state":"merged","dir":"source","successor":"target","merge_id":"em_elsewhere"},
                "other":{"state":"merged","dir":"other","successor":"someone_else","merge_id":"em_other"}
            }})
            .to_string(),
        );
        solstone_core_entity::save_entity_identity(
            root.path(),
            "target",
            &json!({"id":"target","name":"Target","aka":[],"emails":[]}),
            None,
        )
        .expect("target identity");

        let entity = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept",
            json!({"facet":"work","source_slug":"source","target_slug":"target"}),
        )
        .await;
        assert_eq!(entity["status"], "accepted", "{entity}");
        assert_eq!(entity["merge_id"], "em_elsewhere");
        assert_eq!(entity["candidate"]["status"], "accepted");

        // A speaker suggestion asks for the source's name to stay on the
        // target; the merge made elsewhere didn't keep it.
        let accept_speaker = || {
            post_json(
                routes(root.path().to_path_buf()),
                "/app/curation/api/speaker/accept",
                json!({"key":"source|target","source_id":"source","target_id":"target"}),
            )
        };
        let speaker = accept_speaker().await;
        assert_eq!(speaker["status"], "error", "{speaker}");
        assert!(
            speaker["error"].as_str().is_some_and(
                |error| error.contains("merged into \"Target\", without keeping its name")
            ),
            "{speaker}"
        );
        solstone_core_entity::save_entity_identity(
            root.path(),
            "target",
            &json!({"id":"target","name":"Target","aka":["src person"],"emails":[]}),
            None,
        )
        .expect("target identity with the name");
        let speaker = accept_speaker().await;
        assert_eq!(speaker["status"], "accepted", "{speaker}");
        assert_eq!(speaker["merge_id"], "em_elsewhere");

        // Merged into someone else: not this pair's merge, so nothing is
        // accepted and the suggestion stays open.
        let other = post_json(
            routes(root.path().to_path_buf()),
            "/app/curation/api/entity/accept",
            json!({"facet":"work","source_slug":"other","target_slug":"target"}),
        )
        .await;
        assert_eq!(other["status"], "error", "{other}");
        let open =
            solstone_core_entity::load_merge_candidates(root.path(), Some("work"), Some("open"))
                .expect("candidates");
        assert_eq!(open.len(), 1);
        assert_eq!(open[0]["source_slug"], "other");
    }

    #[test]
    fn load_state_preserves_hostile_strings_in_json() {
        let root = crate::test_support::phase_root("established_empty");
        let hostile_query = "<script>alert('xss')</script> & \"foo\"";
        solstone_core_entity::save_entity_identity(
            root.path(),
            "candidate_entity",
            &json!({"id": "candidate_entity", "name": "Candidate Entity"}),
            None,
        )
        .expect("save entity");
        let obs = solstone_core_entity::AmbiguityObservation {
            scope: json!({"kind": "journal"}),
            query: hostile_query.to_owned(),
            normalized_query: "script alert xss script foo".to_owned(),
            observed_tier: 5,
            ranked_candidates: vec![
                json!({"id": "candidate_entity", "name": "Candidate Entity", "tier": 5, "score": 80.0}),
            ],
            origin: json!({"lane": "segment", "day": "20260804", "segment_id": "s1"}),
        };
        solstone_core_entity::record_ambiguity_observation(root.path(), &obs).expect("record");

        let state = load_state(
            root.path(),
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("load_state");
        let amb_items = state["ambiguity_items"]
            .as_array()
            .expect("ambiguity_items");
        assert_eq!(amb_items[0]["name"], hostile_query);
    }

    #[test]
    fn entity_merge_open_list_matches_parent_fixture() {
        let root = crate::test_support::phase_root("established_empty");
        let candidates = [
            r#"{"facet":"work","source_slug":"echo","target_slug":"foxtrot","status":"open","evidence":{"detection_count":9}}"#,
            r#"{"facet":"personal","source_slug":"carol","target_slug":"dora","evidence":{"detection_count":5}}"#,
            r#"{"facet":"work","source_slug":"bravo","target_slug":"alpha","status":"open","evidence":{"detection_count":5}}"#,
            r#"{"facet":"home","source_slug":"alpha","target_slug":"bravo","status":"open","evidence":{"detection_count":"3"}}"#,
            r#"{"facet":"work","source_slug":"alpha","target_slug":"bravo","status":"open","evidence":{"detection_count":2}}"#,
            r#"{"facet":"work","source_slug":"alpha","target_slug":"carol","status":"open","evidence":{"detection_count":1}}"#,
            r#"{"facet":"work","source_slug":"golf","target_slug":"hotel","status":"open","evidence":{"detection_count":100},"review":{"suppression":{"reason":"stale","at":"2026-01-01T00:00:00Z","evidence_key":"work|golf|hotel"}}}"#,
            r#"{"facet":"work","source_slug":"india","target_slug":"juliet","status":"dismissed","evidence":{"detection_count":100}}"#,
        ].join("\n") + "\n";
        crate::test_support::write(
            &root.path().join("entities/review-candidates.jsonl"),
            &candidates,
        );
        std::fs::create_dir_all(root.path().join("entities/echo")).expect("mkdir echo");
        std::fs::write(
            root.path().join("entities/echo/entity.json"),
            r#"{"id":"echo","name":"Echo","blocked":"true"}"#,
        )
        .expect("write echo identity");
        for (id, name) in [
            ("alpha", "Alpha"),
            ("bravo", "Bravo"),
            ("carol", "Carol"),
            ("dora", "Dora"),
            ("foxtrot", "Foxtrot"),
        ] {
            solstone_core_entity::save_entity_identity(
                root.path(),
                id,
                &json!({"id": id, "name": name}),
                None,
            )
            .expect("seed live entity");
        }

        let state = load_state(
            root.path(),
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("load_state");
        let items = state["entity_items"].as_array().expect("entity_items");
        assert_eq!(items.len(), 5);

        let expected = [
            ("personal|carol|dora", 5, 5.0, "carol", "dora", "personal"),
            ("work|bravo|alpha", 5, 5.0, "bravo", "alpha", "work"),
            ("home|alpha|bravo", 3, 3.0, "alpha", "bravo", "home"),
            ("work|alpha|bravo", 2, 2.0, "alpha", "bravo", "work"),
            ("work|alpha|carol", 1, 1.0, "alpha", "carol", "work"),
        ];

        for (index, (key, strength, composite, source_slug, target_slug, facet)) in
            expected.iter().enumerate()
        {
            let item = &items[index];
            assert_eq!(item["key"], *key, "item {index} key mismatch");
            assert_eq!(
                item["strength"], *strength,
                "item {index} strength mismatch"
            );
            assert_eq!(
                item["composite"], *composite,
                "item {index} composite mismatch"
            );
            assert_eq!(
                item["source_slug"], *source_slug,
                "item {index} source_slug mismatch"
            );
            assert_eq!(
                item["target_slug"], *target_slug,
                "item {index} target_slug mismatch"
            );
            assert_eq!(item["facet"], *facet, "item {index} facet mismatch");
        }

        let set_aside = state["set_aside_items"]
            .as_array()
            .expect("set_aside_items");
        let golf_hotel = set_aside
            .iter()
            .find(|item| item["source_slug"] == "golf" && item["target_slug"] == "hotel");
        assert!(golf_hotel.is_some(), "golf/hotel must be in set-aside");
        assert_eq!(golf_hotel.unwrap()["kind"], "entity_merge_set_aside");

        let india_juliet = set_aside
            .iter()
            .find(|item| item["source_slug"] == "india" && item["target_slug"] == "juliet");
        assert!(
            india_juliet.is_none(),
            "india/juliet must not be in set-aside"
        );

        let echo_foxtrot = set_aside
            .iter()
            .find(|item| item["source_slug"] == "echo" && item["target_slug"] == "foxtrot");
        assert!(
            echo_foxtrot.is_none(),
            "echo/foxtrot must not be in set-aside"
        );
    }

    #[test]
    fn pair_pages_use_rounded_scores_and_canonical_keys() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("speakers")).unwrap();
        let rows = [
            ("c", 0.704, "open"),
            ("b", 0.70, "open"),
            ("d", 0.81, "open"),
            ("e", 0.90, "closed"),
        ]
        .into_iter()
        .map(|(a, score, status)| {
            format!(
                "{}\n",
                json!({
                    "key":pair_key(a,"a"),"anchor_a":a,"anchor_b":"a","status":status,
                    "evidence":{"similarity":score}
                })
            )
        })
        .collect::<String>();
        fs::write(
            root.join("speakers/candidate-pair-review-candidates.jsonl"),
            rows,
        )
        .unwrap();
        let mut query = StateQuery {
            limit: Some(1),
            ..Default::default()
        };
        let first = load_state(root, "en-US", &query).unwrap();
        assert_eq!(first["totals"]["pair"], 3);
        assert_eq!(
            first["speaker_candidate_pair_items"][0]["key"],
            pair_key("a", "d")
        );
        query.group = Some("pair".into());
        query.offset = Some(1);
        let page = load_state(root, "en-US", &query).unwrap();
        assert_eq!(page["total"], 3);
        assert_eq!(page["items"].as_array().unwrap().len(), 1);
        assert_eq!(page["items"][0]["key"], pair_key("a", "b"));
        assert!(pair_page(root, 3, 1, false).unwrap().0.is_empty());
    }

    // Thousands of pairs can wait, so the first ones have to be the ones that
    // matter: both voices heard a lot, however close the match is.
    #[test]
    fn pairs_of_voices_heard_most_come_first() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let rows = [
            ("close", 0.95, 30, 31),
            ("one-loud", 0.90, 5000, 32),
            ("both-loud", 0.50, 400, 900),
        ]
        .into_iter()
        .map(|(a, score, source, target)| {
            format!(
                "{}\n",
                json!({
                    "key":pair_key(a,"z"),"anchor_a":a,"anchor_b":"z","status":"open",
                    "evidence":{"similarity":score,"source_intervals":source,"target_intervals":target}
                })
            )
        })
        .collect::<String>();
        crate::test_support::write(
            &root.join("speakers/candidate-pair-review-candidates.jsonl"),
            &rows,
        );
        let order = pair_page(root, 0, 10, false)
            .unwrap()
            .0
            .iter()
            .map(|item| string(item, "source_slug"))
            .collect::<Vec<_>>();
        assert_eq!(order, ["both-loud", "one-loud", "close"]);
    }

    #[test]
    fn a_pair_shows_the_owner_only_what_that_voice_said_in_each_recording() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let url = |segment: &str| {
            format!("/app/speakers/api/serve_audio/20260510/mic/{segment}/audio.flac")
        };
        let sample = |segment: &str, voice: i64| {
            json!({"day":"20260510","stream":"mic","segment_key":segment,"source":"audio",
                "cluster_label":voice,"audio_url":url(segment)})
        };
        for (segment, rows) in [
            (
                "100000_300",
                vec![
                    json!({"start":"10:00:05","speaker":1,"text":"hi"}),
                    json!({"start":"10:01:10","speaker":1,"text":"the  boat leaves\nat noon"}),
                    json!({"start":"10:02:00","speaker":2,"text":"then we should pack the lunches tonight"}),
                ],
            ),
            (
                "110000_300",
                vec![json!({"start":"11:00:02","text":"one voice, talking alone"})],
            ),
            (
                "120000_300",
                vec![json!({"start":"12:00:02","speaker":2,"text":""})],
            ),
        ] {
            let transcript = std::iter::once(json!({"raw":"audio.flac"}))
                .chain(rows)
                .map(|row| format!("{row}\n"))
                .collect::<String>();
            crate::test_support::write(
                &root.join(format!("chronicle/20260510/mic/{segment}/audio.jsonl")),
                &transcript,
            );
        }
        crate::test_support::write(
            &root.join("speakers/candidate-pair-review-candidates.jsonl"),
            &format!(
                "{}\n",
                json!({
                    "key":pair_key("a","b"),"anchor_a":"a","anchor_b":"b","status":"open",
                    "evidence":{
                        "source_samples":[sample("100000_300",1), sample("110000_300",-1)],
                        "target_samples":[sample("120000_300",2), sample("100000_300",2)],
                    }
                })
            ),
        );
        let words = |side: &str| {
            pair_page(root, 0, 1, true).unwrap().0[0]["evidence"][side]
                .as_array()
                .unwrap()
                .iter()
                .map(|sample| (sample["words"].clone(), sample["words_start_s"].clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            words("source_samples"),
            [
                (json!("the boat leaves at noon"), json!(70.0)),
                (json!("one voice, talking alone"), json!(2.0)),
            ]
        );
        // The recording with nothing said comes after the one with words.
        assert_eq!(
            words("target_samples"),
            [
                (
                    json!("then we should pack the lunches tonight"),
                    json!(120.0)
                ),
                (Value::Null, Value::Null),
            ]
        );
        // Another reader of the same state gets no words.
        let plain = load_state(root, "en-US", &StateQuery::default()).unwrap();
        assert!(!plain.to_string().contains("the boat"));
    }

    #[test]
    fn long_words_are_cut_at_a_word() {
        assert_eq!(clip_words("short enough", 20), "short enough");
        assert_eq!(clip_words("a few words too many", 12), "a few words…");
        assert_eq!(clip_words(&"日".repeat(30), 10).chars().count(), 10);
    }

    #[test]
    fn a_recording_in_the_trash_leaves_every_pair_that_shares_it() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let samples = r#"[{"day":"20260510","segment_key":"100000_300"},{"day":"20260510","segment_key":"103000_300"}]"#;
        let rows: String = [("alpha", "bravo"), ("alpha", "charlie")]
            .iter()
            .map(|(a, b)| {
                format!(
                    "{{\"key\":\"[\\\"{a}\\\",\\\"{b}\\\"]\",\"anchor_a\":\"{a}\",\"anchor_b\":\"{b}\",\"status\":\"open\",\"similarity\":0.7,\"evidence\":{{\"source_samples\":{samples},\"target_samples\":{samples}}}}}\n"
                )
            })
            .collect();
        fs::create_dir_all(root.join("speakers")).expect("speakers dir");
        fs::write(
            root.join("speakers/candidate-pair-review-candidates.jsonl"),
            rows,
        )
        .expect("pair rows");
        for key in ["100000_300", "103000_300"] {
            fs::create_dir_all(root.join("chronicle/20260510").join(key)).expect("segment");
        }
        fs::write(
            root.join("chronicle/20260510/100000_300/tombstone.json"),
            "{}",
        )
        .expect("tombstone");
        assert!(
            solstone_core_speaker_resolve::owner_candidate_hydrate::sample_removed(
                root,
                &json!({"day": "20260510", "segment_key": "100000_300"}),
            )
        );

        let state = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state");
        let pairs = state["speaker_candidate_pair_items"]
            .as_array()
            .expect("pair items");
        assert_eq!(pairs.len(), 2);
        for pair in pairs {
            for side in ["source_samples", "target_samples"] {
                let kept: Vec<&str> = pair["evidence"][side]
                    .as_array()
                    .expect("samples")
                    .iter()
                    .filter_map(|sample| sample["segment_key"].as_str())
                    .collect();
                assert_eq!(kept, ["103000_300"], "{side} of {}", pair["key"]);
            }
        }
    }

    #[tokio::test]
    async fn summary_returns_zero_on_empty_established_journal() {
        let temp = tempfile::tempdir().expect("tempdir");
        let config_dir = temp.path().join("config");
        fs::create_dir_all(&config_dir).expect("create config dir");
        fs::write(
            config_dir.join("journal.json"),
            br#"{"setup":{"completed_at":1767225600}}"#,
        )
        .expect("write journal.json");
        let response = routes(temp.path().to_path_buf())
            .oneshot(
                Request::get("/app/curation/api/summary")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("json");
        assert_eq!(body, json!({ "to_review": 0 }));
        assert_eq!(to_review_count(temp.path()), 0);
    }

    #[test]
    fn to_review_count_matches_summary_and_skips_entity_merges() {
        let root_dir = crate::test_support::phase_root("populated");
        let root = root_dir.path();
        let state = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("load_state");
        let expected = suggestions_to_review(&state);
        assert!(
            expected > 0,
            "populated fixture has open curation items to review"
        );
        assert!(
            !state["entity_items"].as_array().unwrap().is_empty(),
            "populated fixture also carries entity merge items that to_review excludes"
        );
        assert_eq!(to_review_count(root), expected);

        // A review uses one assertion snapshot; the next review sees a new decision.
        save_person(root, "sample-a");
        save_person(root, "sample-b");
        let row = json!({"status":"open","source_id":"sample-a","target_id":"sample-b"});
        let mut rows = visible_speakers(root, vec![row.clone(), row.clone()]);
        assert!(rows.next().is_some());
        keep_separate::record_keep_separate_assertion(
            root, "sample-b", "sample-a", "owner", None, 1,
        )
        .expect("record owner's decision");
        assert!(rows.next().is_some());
        assert_eq!(visible_speakers(root, vec![row]).count(), 0);
    }

    #[test]
    fn deleted_and_hidden_entity_slugs_are_filtered_from_curation_state() {
        let root = crate::test_support::phase_root("established_empty");
        for (id, name) in [("live-a", "Live A"), ("live-b", "Live B")] {
            solstone_core_entity::save_entity_identity(
                root.path(),
                id,
                &json!({"id": id, "name": name}),
                None,
            )
            .expect("seed live");
        }
        solstone_core_entity::save_entity_identity(
            root.path(),
            "hidden-c",
            &json!({"id": "hidden-c", "name": "Hidden C", "blocked": true}),
            None,
        )
        .expect("seed hidden");
        let candidates = [
            r#"{"facet":"work","source_slug":"live-a","target_slug":"live-b","status":"open","evidence":{"detection_count":4}}"#,
            r#"{"facet":"work","source_slug":"deleted-slug","target_slug":"live-b","status":"open","evidence":{"detection_count":9}}"#,
            r#"{"facet":"work","source_slug":"hidden-c","target_slug":"live-b","status":"open","evidence":{"detection_count":8}}"#,
        ]
        .join("\n")
            + "\n";
        crate::test_support::write(
            &root.path().join("entities/review-candidates.jsonl"),
            &candidates,
        );

        let state = load_state(
            root.path(),
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("load_state");
        let items = state["entity_items"].as_array().expect("entity_items");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["source_slug"], "live-a");
        assert_eq!(items[0]["target_slug"], "live-b");
    }

    #[test]
    fn strip_missing_pair_audio_keeps_present_files_and_drops_missing() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let present = root.join("chronicle/20260510/mic/100000_300/audio.flac");
        fs::create_dir_all(present.parent().unwrap()).expect("seg dir");
        fs::write(&present, b"flac").expect("audio");
        let mut payload = json!({
            "speaker_candidate_pair_items": [{
                "evidence": {
                    "source_samples": [
                        { "day": "20260510", "audio_url": "/app/speakers/api/serve_audio/20260510/mic/100000_300/audio.flac" },
                        { "day": "20250820", "audio_url": "/app/speakers/api/serve_audio/20250820/091016_59/raw.flac" }
                    ],
                    "target_samples": [
                        { "day": "20260510", "audio_url": "/app/speakers/api/serve_audio/20260510/../escape.flac" }
                    ]
                }
            }]
        });
        strip_missing_pair_audio_in_state(root, &mut payload);
        let src = payload["speaker_candidate_pair_items"][0]["evidence"]["source_samples"]
            .as_array()
            .unwrap();
        assert_eq!(
            src[0]["audio_url"],
            "/app/speakers/api/serve_audio/20260510/mic/100000_300/audio.flac"
        );
        assert!(src[1].get("audio_url").is_none());
        let tgt = payload["speaker_candidate_pair_items"][0]["evidence"]["target_samples"]
            .as_array()
            .unwrap();
        assert!(tgt[0].get("audio_url").is_none());
    }

    #[test]
    fn compact_set_aside_origins_caps_and_deduplicates_by_day() {
        let mut raw = Vec::new();
        for day_idx in 1..=25u32 {
            let day = format!("202607{:02}", day_idx);
            for dup in 0..10 {
                raw.push(json!({
                    "day": day,
                    "facet": "work",
                    "lane": "participation",
                    "record_id": format!("r_{dup}"),
                }));
            }
        }
        let compacted = compact_set_aside_origins(Value::Array(raw));
        let arr = compacted.as_array().expect("origins array");
        assert_eq!(arr.len(), MAX_SET_ASIDE_ORIGIN_DAYS);
        assert_eq!(arr[0]["day"], "20260725");
        assert_eq!(arr[MAX_SET_ASIDE_ORIGIN_DAYS - 1]["day"], "20260714");
    }

    #[tokio::test]
    async fn an_old_facet_suggestion_is_neither_listed_nor_counted_and_a_moment_has_its_title() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).expect("facet");
        let suggested = |name: &str, last_backed: &str| {
            let sample =
                |segment: &str| json!({"day": last_backed, "stream": "desk", "segment": segment});
            json!({"name": name, "name_key": name, "status": "open", "count": 4,
                "first_surfaced": last_backed, "last_surfaced": "20260330", "last_backed": last_backed,
                "evidence": {"samples": [sample("100000_300"), sample("110000_300")]}})
            .to_string()
        };
        crate::test_support::write(
            &root.join("facets/review-candidates.jsonl"),
            &[
                suggested("garden", "20260320"),
                suggested("boat", "20260102"),
            ]
            .join("\n"),
        );
        crate::test_support::write(
            &root.join("facets/work/activities/20260320.jsonl"),
            &json!({"id": "a", "activity": "meeting", "title": "Seed order",
                "stream": "desk", "segments": ["100000_300"]})
            .to_string(),
        );
        let read = async |path: &str| {
            let response = routes(root.to_path_buf())
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            serde_json::from_slice::<Value>(&body).expect("json")
        };
        let titles = |state: &Value| {
            state["facet_items"]
                .as_array()
                .expect("facet_items")
                .iter()
                .map(|item| {
                    let samples = &item["evidence"]["samples"];
                    (
                        item["key"].clone(),
                        samples[0]["title"].clone(),
                        samples[1]["title"].clone(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let page = read("/app/curation/api/state?limit=20&owner_view=true").await;
        assert_eq!(
            titles(&page),
            [(json!("garden"), json!("Seed order"), Value::Null)]
        );
        let plain = read("/app/curation/api/state").await;
        assert_eq!(
            titles(&plain),
            [(json!("garden"), Value::Null, Value::Null)]
        );
        assert_eq!(read("/app/curation/api/summary").await["to_review"], 1);
    }

    #[test]
    fn open_facet_candidate_matching_active_facet_is_excluded() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let active_dir = root.join("facets").join("personal");
        fs::create_dir_all(&active_dir).expect("create active facet dir");
        fs::write(
            active_dir.join("facet.json"),
            r#"{"title":"Personal","description":"personal"}"#,
        )
        .expect("write active facet");
        solstone_core_facets::record_facet_candidates(
            root,
            "20261213",
            &[
                solstone_core_facets::SpeculativeFacetCandidate {
                    name: "Personal".to_owned(),
                    name_key: "personal".to_owned(),
                    count: 3,
                    window_days: 14,
                    last_backed: "20261213".to_owned(),
                    samples: Vec::new(),
                },
                solstone_core_facets::SpeculativeFacetCandidate {
                    name: "Garden".to_owned(),
                    name_key: "garden".to_owned(),
                    count: 3,
                    window_days: 14,
                    last_backed: "20261213".to_owned(),
                    samples: Vec::new(),
                },
            ],
        )
        .expect("record candidates");

        let state = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery {
                owner_view: true,
                ..Default::default()
            },
        )
        .expect("load_state");
        let keys: Vec<&str> = state["facet_items"]
            .as_array()
            .expect("facet_items")
            .iter()
            .filter_map(|v| v.get("key").and_then(Value::as_str))
            .collect();
        assert_eq!(keys, vec!["garden"]);
        assert_eq!(to_review_count(root), 1);
    }

    #[test]
    fn suggestions_are_one_facet_by_name_and_hidden_by_title() {
        let temp = tempfile::tempdir().expect("temp journal");
        let root = temp.path();
        // A folder name an earlier version gave this title.
        solstone_core_facets::create_facet(root, "cole", "École", "", "", "", None)
            .expect("create facet");
        let candidate = |name: &str| solstone_core_facets::SpeculativeFacetCandidate {
            name: name.to_owned(),
            name_key: name.to_lowercase(),
            count: 3,
            window_days: 14,
            last_backed: "20261213".to_owned(),
            samples: Vec::new(),
        };
        let names = ["École", "会议A", "会议_a", "授课A", "Mom's", "Mom’s"];
        solstone_core_facets::record_facet_candidates(root, "20261213", &names.map(candidate))
            .expect("record candidates");
        let state = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery {
                owner_view: true,
                ..Default::default()
            },
        )
        .expect("load_state");
        let mut groups: Vec<&str> = state["facet_items"]
            .as_array()
            .expect("facet_items")
            .iter()
            .map(|item| item["name_group"].as_str().expect("name_group"))
            .collect();
        groups.sort_unstable();
        assert_eq!(groups, ["mom-s", "mom-s", "会议a", "会议a", "授课a"]);
        assert_eq!(to_review_count(root), 3);
    }

    #[test]
    fn visible_speakers_carries_dismissals_watermarks_and_fails_closed() {
        let temp = tempfile::tempdir().expect("temp journal");
        let root = temp.path();
        for (id, name) in [
            ("alex_chen", "Alex Chen"),
            ("alex_chen_lee", "Alex Chen Lee"),
            ("alex", "Alex"),
        ] {
            solstone_core_entity::save_entity_identity(
                root,
                id,
                &json!({"id":id,"name":name,"type":"Person"}),
                None,
            )
            .expect("identity");
        }
        let encoder = EncoderIdentity {
            id: "unresolved".into(),
            sha256: "0".repeat(64),
            width: 256,
        };
        // 1. Carried keep-separate watermark hides detection_count <= 1 and reveals detection_count == 2.
        keep_separate::record_keep_separate_assertion(root, "alex_chen", "alex", "review", None, 1)
            .expect("keep separate");
        commit_entity_merge(
            root,
            "alex_chen",
            "alex_chen_lee",
            EntityMergeOptions {
                keep_source_as_aka: true,
            },
            &encoder,
        )
        .expect("merge");
        let surv = solstone_core_speaker_resolve::name_variant_scan::NameVariantCandidate {
            source_id: "alex".into(),
            source_label: "Alex".into(),
            target_id: "alex_chen_lee".into(),
            target_label: "Alex Chen Lee".into(),
            similarity: 0.97,
            readiness: "ready".into(),
        };
        speaker_store::record_name_variant_candidate(root, &surv).expect("det 1");
        let state1 = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state 1");
        assert_eq!(state1["speaker_items"], json!([]));
        assert_eq!(to_review_count(root), 0);

        // Detection 2 exceeds watermark (2 > 1) -> visible again.
        speaker_store::record_name_variant_candidate(root, &surv).expect("det 2");
        let state2 = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state 2");
        assert_eq!(state2["speaker_items"].as_array().map(Vec::len), Some(1));
        assert_eq!(to_review_count(root), 1);

        // 2. Carried speaker dismissal hides pre-existing open survivor row in both load_state and badge count.
        let mut rows = speaker_store::load_candidates(root).expect("rows");
        rows.push(json!({
            "source_id": "alex",
            "source_label": "Alex",
            "target_id": "alex_chen",
            "target_label": "Alex Chen",
            "status": "dismissed",
            "similarity": 0.97,
            "readiness": "ready",
            "evidence": {"detection_count": 1},
        }));
        solstone_core_journal_io::write_jsonl(
            root.join("speakers/review-candidates.jsonl"),
            rows,
            solstone_core_journal_io::AtomicWriteOptions::default(),
        )
        .expect("write candidates");
        let state3 = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state 3");
        assert_eq!(state3["speaker_items"], json!([]));
        assert_eq!(to_review_count(root), 0);

        // 3. Malformed retired.json or keep-separate.jsonl fails closed to 0 speaker items.
        let open_only = vec![json!({
            "source_id": "alex",
            "source_label": "Alex",
            "target_id": "alex_chen_lee",
            "target_label": "Alex Chen Lee",
            "status": "open",
            "similarity": 0.97,
            "readiness": "ready",
            "evidence": {"detection_count": 5},
        })];
        solstone_core_journal_io::write_jsonl(
            root.join("speakers/review-candidates.jsonl"),
            open_only,
            solstone_core_journal_io::AtomicWriteOptions::default(),
        )
        .expect("write open only");
        assert_eq!(to_review_count(root), 1);
        let retired_backup = fs::read(root.join("entities/retired.json")).expect("backup");
        fs::write(root.join("entities/retired.json"), "{broken").expect("corrupt retired");
        let state_bad_retired = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state bad retired");
        assert_eq!(state_bad_retired["speaker_items"], json!([]));
        assert_eq!(to_review_count(root), 0);
        fs::write(root.join("entities/retired.json"), retired_backup).expect("restore retired");
        fs::write(root.join("speakers/keep-separate.jsonl"), "{broken\n").expect("corrupt ks");
        let state_bad_ks = load_state(
            root,
            solstone_core_convey_http::window_catalog::ENGLISH,
            &StateQuery::default(),
        )
        .expect("state bad ks");
        assert_eq!(state_bad_ks["speaker_items"], json!([]));
        assert_eq!(to_review_count(root), 0);
    }

    #[test]
    fn a_speaker_pair_kept_separate_elsewhere_is_not_listed() {
        for store in ["duplicate", "agent"] {
            let temp = tempfile::tempdir().expect("temp journal");
            let root = temp.path();
            let found = |source: &str, target: &str| {
                json!({"source_id":source,"source_label":source,"target_id":target,
                    "target_label":target,"status":"open","similarity":0.97,
                    "readiness":"ready","evidence":{"detection_count":5}})
            };
            for id in ["alex", "alex_chen", "bo", "bob"] {
                save_person(root, id);
            }
            solstone_core_journal_io::write_jsonl(
                root.join("speakers/review-candidates.jsonl"),
                vec![found("alex", "alex_chen"), found("bo", "bob")],
                solstone_core_journal_io::AtomicWriteOptions::default(),
            )
            .expect("open rows");
            assert_eq!(to_review_count(root), 2);
            solstone_core_entity::test_refusals::keep_separate_in(root, store, "alex", "alex_chen");
            assert_eq!(to_review_count(root), 1, "{store}");
            // Nobody can say who was kept separate, so no one is asked about.
            solstone_core_entity::test_refusals::damage_refusals(root, store);
            assert_eq!(to_review_count(root), 0, "{store}");
        }
    }

    fn save_person(root: &Path, id: &str) {
        let identity = json!({"id":id,"name":id,"type":"Person"});
        solstone_core_entity::save_entity_identity(root, id, &identity, None).expect("identity");
    }

    fn write_speaker_rows(root: &Path, rows: &[(&str, &str, &str)]) {
        let rows = rows.iter().map(|(source, target, status)| {
            json!({"source_id":source,"source_label":source,"target_id":target,
                "target_label":target,"status":status,"similarity":0.97,"readiness":"ready",
                "suppressed_by_keep_separate":*status == "suppressed",
                "evidence":{"detection_count":1}})
        });
        solstone_core_journal_io::write_jsonl(
            root.join("speakers/review-candidates.jsonl"),
            rows.collect::<Vec<_>>(),
            solstone_core_journal_io::AtomicWriteOptions::default(),
        )
        .expect("speaker rows");
    }

    /// Neither side can be gone, hidden or already part of someone else: there
    /// is no voice of theirs to compare, and accepting would fail.
    #[test]
    fn a_speaker_suggestion_needs_both_entities() {
        let temp = tempfile::tempdir().expect("temp journal");
        let root = temp.path();
        for id in ["alex", "bo", "cal", "dee", "merged", "kept"] {
            save_person(root, id);
        }
        let hidden = json!({"id":"hidden","name":"hidden","type":"Person","blocked":true});
        solstone_core_entity::save_entity_identity(root, "hidden", &hidden, None).expect("hide");
        commit_entity_merge(
            root,
            "merged",
            "kept",
            KEEP_SOURCE_NAME,
            &unresolved_voiceprint_encoder(),
        )
        .expect("merge");
        write_speaker_rows(
            root,
            &[
                ("alex", "bo", "open"),
                ("alex", "deleted", "open"),
                ("cal", "hidden", "open"),
                ("dee", "merged", "open"),
            ],
        );
        let rows = speaker_store::load_candidates(root).expect("rows");
        let shown: Vec<_> = visible_speakers(root, rows)
            .map(|row| string(&row, "target_id"))
            .collect();
        assert_eq!(shown, ["bo"]);
        assert_eq!(to_review_count(root), 1);
    }

    /// A pair set aside as kept separate is shown again once that answer no
    /// longer stands, and then it can be looked at and answered.
    #[tokio::test]
    async fn a_speaker_suggestion_that_is_shown_can_be_answered() {
        let temp = tempfile::tempdir().expect("temp journal");
        let root = temp.path();
        for id in ["alex", "alex_chen", "bo", "bob", "cal", "cale"] {
            save_person(root, id);
        }
        write_speaker_rows(
            root,
            &[
                ("alex", "alex_chen", "suppressed"),
                ("bo", "bob", "suppressed"),
                ("cal", "cale", "suppressed"),
            ],
        );
        keep_separate::record_keep_separate_assertion(root, "cal", "cale", "review", None, 1)
            .expect("keep separate");
        assert_eq!(to_review_count(root), 2);
        for (action, source, target, status) in [
            ("preview", "alex", "alex_chen", "preview"),
            ("accept", "alex", "alex_chen", "accepted"),
            ("dismiss", "bo", "bob", "dismissed"),
            ("preview", "cal", "cale", "error"),
            ("accept", "cal", "cale", "error"),
        ] {
            let answer = post_json(
                routes(root.to_path_buf()),
                &format!("/app/curation/api/speaker/{action}"),
                json!({"key":speaker_key(source, target),"source_id":source,"target_id":target}),
            )
            .await;
            assert_eq!(answer["status"], status, "{action} {source}: {answer}");
        }
        assert_eq!(to_review_count(root), 0);
    }
}
