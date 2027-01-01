// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{borrow::Cow, collections::BTreeMap, path::PathBuf};

use axum::{
    Extension, Router,
    extract::Query,
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use jiff::{Timestamp, civil::Date};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::window_catalog::{
    ENGLISH, entity_type_label, list, response_locale, strings, text,
};
use solstone_core_format::agent_memory::{Coordinate, SourceKey};
use solstone_core_format::content::{
    EntryActivity, entry_activities, is_activity_path, owner_activity,
};
use solstone_core_format::markdown::plain_text_from_literal;
use solstone_core_format::stored_markdown::{
    DisplayUse, IndexedDisplay, is_display_document, location_day,
};
use solstone_core_indexer_query::{
    IndexAccessError, IndexedCalendarDisplay, IndexedEntry, OwnerBoundary, OwnerIndex,
    QueryBoundary, Said, SaidAt, SearchHit, SearchMetadata, SearchRequest, SearchedWords,
    open_owner_index, read_indexed_entry, read_owner_entry_for_display,
};
use solstone_core_indexer_query::{
    memory_row_matches_original, open_own_memory_index, read_own_memory_row,
};
use solstone_core_journal_io::bounded_read::{JournalReadError, MAX_BYTES, read_text};
use solstone_core_journal_io::{JournalRoot, is_day_key, read_relative_file_bounded};
use solstone_core_memory_original::{OriginalRead, read_original};

use crate::{owner_text, talent_outputs};

const SHELL: &[u8] = include_bytes!("../../solstone-core-convey-shell/assets/static/shell.html");
const WORKSPACE: &str = include_str!("../assets/search.html");

pub fn router(journal_root: PathBuf) -> Router {
    let search_root = journal_root.clone();
    let status_root = journal_root.clone();
    let agents_root = journal_root.clone();
    let entry_root = journal_root.clone();
    Router::new()
        .route(
            "/app/search/api/entry",
            get(
                move |query: Query<EntryQuery>, locale: Option<Extension<ResponseLocale>>| {
                    entry_api(entry_root.clone(), query, response_locale(locale))
                },
            ),
        )
        .route(
            "/app/search/api/search",
            get(
                move |query: Query<SearchQuery>, locale: Option<Extension<ResponseLocale>>| {
                    search_api(search_root.clone(), query, response_locale(locale))
                },
            )
            .layer(solstone_core_convey_http::coalesce::layer()),
        )
        .route(
            "/app/search/api/status",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                status_api(status_root.clone(), response_locale(locale))
            }),
        )
        .route(
            "/app/search/api/agents",
            get(
                move |query: Query<AgentsQuery>, locale: Option<Extension<ResponseLocale>>| {
                    agents_api(agents_root.clone(), query, response_locale(locale))
                },
            ),
        )
        .route(
            "/app/search/api/read",
            get(
                move |query: Query<ReadQuery>, locale: Option<Extension<ResponseLocale>>| {
                    read_api(journal_root.clone(), query, response_locale(locale))
                },
            ),
        )
}

pub async fn shell() -> Response {
    asset(SHELL)
}

pub async fn root() -> Redirect {
    Redirect::permanent("/app/search/")
}

pub async fn workspace() -> Response {
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(axum::body::Body::from(WORKSPACE))
        .expect("embedded search workspace response")
}

#[derive(Clone, Default, Deserialize)]
pub(crate) struct SearchQuery {
    pub(crate) q: Option<String>,
    pub(crate) limit: Option<usize>,
    pub(crate) offset: Option<usize>,
    pub(crate) facet: Option<String>,
    pub(crate) agent: Option<String>,
    pub(crate) stream: Option<String>,
    pub(crate) time_bucket: Option<String>,
    pub(crate) day_from: Option<String>,
    pub(crate) day_to: Option<String>,
    #[serde(default)]
    pub(crate) owner_view: bool,
    #[serde(default)]
    pub(crate) transactions: bool,
}

async fn search_api(
    journal_root: PathBuf,
    Query(query): Query<SearchQuery>,
    locale: &'static str,
) -> Response {
    match tokio::task::spawn_blocking(move || search_response_in(journal_root, query, locale)).await
    {
        Ok(response) => response,
        Err(_) => file_read_failed(
            locale,
            text(locale, "journal.window.search.response.index.read.detail"),
        ),
    }
}

async fn status_api(journal_root: PathBuf, locale: &'static str) -> Response {
    match tokio::task::spawn_blocking(move || status_response_in(journal_root, locale)).await {
        Ok(response) => response,
        Err(_) => file_read_failed(
            locale,
            text(locale, "journal.window.search.response.index.read.detail"),
        ),
    }
}

fn rebuild_working(journal: &std::path::Path) -> bool {
    solstone_core_indexer_todo::listed_attempts(journal, solstone_core_indexer_todo::Token::Rebuild)
        .is_ok_and(|attempts| attempts.is_some_and(|attempts| attempts < 3))
}

fn status_response_in(journal_root: PathBuf, locale: &str) -> Response {
    let access = open_owner_index(&journal_root, OwnerBoundary);
    let db_absent = matches!(access, Err(IndexAccessError::Absent { .. }));
    let db_unreadable = matches!(access, Err(IndexAccessError::Unreadable { .. }));
    drop(access);

    // The page polls this every few seconds while the index rebuilds: serve the
    // kept read the health page uses, never a fresh 30-day read per poll.
    let observations = solstone_core_system_health::read_indexing_observations_recent(
        &journal_root,
        Timestamp::now(),
    );
    let health = solstone_core_system_health::evaluate_index_health_recent_in(
        &journal_root,
        &observations,
        locale,
    );
    let rebuild_active = rebuild_working(&journal_root);
    let build_active =
        solstone_core_indexer_query::full_pass_working(&journal_root) || rebuild_active;
    let state = if health.state == solstone_core_system_health::IndexHealthState::Failing
        || db_unreadable
    {
        "failing"
    } else if db_absent {
        if build_active { "rebuilding" } else { "absent" }
    } else if health.state == solstone_core_system_health::IndexHealthState::Building
        || rebuild_active
    {
        "rebuilding"
    } else if health.state == solstone_core_system_health::IndexHealthState::Behind {
        "behind"
    } else {
        "ready"
    };

    axum::Json(json!({
        "state": state,
        "pending_changes": health.pending,
        "indexed": health.indexed,
        "discovered": health.discovered,
        "retained": health.retained,
        "retained_prune_guarded": health.retained_prune_guarded,
        "edges_failed": health.edges_failed,
    }))
    .into_response()
}

#[cfg(test)]
pub(crate) fn search_response(journal_root: PathBuf, query: SearchQuery) -> Response {
    search_response_in(journal_root, query, ENGLISH)
}

fn search_response_in(journal_root: PathBuf, query: SearchQuery, locale: &str) -> Response {
    let mut owner_index = match open_owner_index(&journal_root, OwnerBoundary) {
        Ok(index) => index,
        Err(error) => return search_failed(&error, locale),
    };
    search_response_with_index_in(&journal_root, &mut owner_index, query, locale)
}

#[cfg(test)]
pub(crate) fn search_response_with_index(
    journal_root: &std::path::Path,
    owner_index: &mut OwnerIndex,
    query: SearchQuery,
) -> Response {
    search_response_with_index_in(journal_root, owner_index, query, ENGLISH)
}

fn search_request(
    query: SearchQuery,
    day_from: Option<&str>,
    day_to: Option<&str>,
) -> SearchRequest {
    let words = query.q.unwrap_or_default().trim().to_owned();
    // Word searches choose how far to relax the terms across the journal.
    // With only transactions and dates, count just the requested days.
    let bounded = query.owner_view && query.transactions && words.is_empty();
    SearchRequest {
        query: words,
        limit: query.limit.unwrap_or(5).clamp(1, 100),
        offset: 0,
        day: None,
        day_from: day_from.filter(|_| bounded).map(str::to_owned),
        day_to: day_to.filter(|_| bounded).map(str::to_owned),
        facet: none_if_blank(query.facet),
        agent: none_if_blank(query.agent),
        stream: none_if_blank(query.stream),
        time_bucket: none_if_blank(query.time_bucket),
        relax: true,
        counts: false,
        order: Default::default(),
        body_owner_words: true,
        glow_owner_text: true,
        transactions: if query.transactions {
            solstone_core_indexer_query::TransactionSearch::Only
        } else {
            Default::default()
        },
        without_entity_entries: false,
    }
}

fn search_response_with_index_in(
    journal_root: &std::path::Path,
    owner_index: &mut OwnerIndex,
    query: SearchQuery,
    locale: &str,
) -> Response {
    let owner_view = query.owner_view;
    let (day_from, day_to) =
        match day_range(query.day_from.as_deref(), query.day_to.as_deref(), locale) {
            Ok(range) => range,
            Err(detail) => return invalid_day(locale, detail),
        };
    let offset = query.offset.unwrap_or(0);
    let transactions = query.transactions;
    let request = search_request(query, day_from.as_deref(), day_to.as_deref());
    let reference = today(journal_root);
    // Possible names are found by the canonical name they label, and only
    // while they still hold; one that doesn't never matches or counts.
    let possible_names = std::sync::Arc::new(solstone_core_possible_names::LiveSegments::new(
        journal_root,
        solstone_core_possible_names::Viewer::Owner,
    ));
    let admitted = std::sync::Arc::clone(&possible_names);
    if let Err(error) = owner_index.admit_possible_names(std::sync::Arc::new(
        move |path: &str, idx: i64, content: &str| admitted.indexed(path, idx, content).is_some(),
    )) {
        return search_failed(&error, locale);
    }
    let filtered_resolved = match owner_index.resolve_counts(&request, reference) {
        Ok(resolved) => resolved,
        Err(error) => return search_failed(&error, locale),
    };

    let filtered = filtered_resolved.counts;
    // The words of the search that found these, which can be fewer than typed.
    let words = filtered_resolved.words;
    let mut days = filtered
        .days
        .iter()
        .filter(|(day, _)| in_range(day, day_from.as_deref(), day_to.as_deref()))
        .map(|(day, count)| (day.clone(), *count))
        .collect::<Vec<_>>();
    days.sort_by(|left, right| right.0.cmp(&left.0));
    // The owner's page lists matches by day, so one with no day isn't counted.
    let total = if owner_view || day_from.is_some() || day_to.is_some() {
        days.iter().map(|(_, count)| count).sum::<u64>()
    } else {
        filtered.total
    };
    if total == 0
        && let Some(detail) = unknown_filter(journal_root, &request, locale)
    {
        return invalid_value(locale, detail);
    }
    let total_days = days.len();
    let page = days.into_iter().skip(offset).take(20).collect::<Vec<_>>();

    let page_days: Vec<String> = page.iter().map(|(day, _)| day.clone()).collect();
    // What an owner's card says is on it once, with the other times it was
    // said. Two purchases can read the same and still be two.
    let mut said_at = BTreeMap::new();
    let mut beside = BTreeMap::new();
    let read = if owner_view && !transactions {
        // A few more than are shown: two can still turn out to read the same.
        owner_index
            .fetch_day_hits_said_once(
                &filtered_resolved.plan,
                &page_days,
                request.limit + 3,
                locale != ENGLISH,
                &|hit: &SearchHit| said_by(hit, &words),
            )
            .map(|days| {
                days.into_iter()
                    .map(|day| {
                        said_at
                            .insert(day.day.clone(), (day.said_at, day.repeats, day.out_of_date));
                        beside.extend(day.beside);
                        (day.day, day.hits)
                    })
                    .collect()
            })
    } else if owner_view && locale != ENGLISH {
        owner_index.fetch_localized_day_hits(&filtered_resolved.plan, &page_days, request.limit)
    } else if owner_view {
        owner_index.fetch_day_hits_with_passages(&filtered_resolved.plan, &page_days, request.limit)
    } else {
        owner_index.fetch_day_hits(&filtered_resolved.plan, &page_days, request.limit)
    };
    let day_hits_vec: Vec<(String, Vec<SearchHit>)> = match read {
        Ok(hits) => hits,
        Err(error) => return search_failed(&error, locale),
    };
    debug_assert_eq!(page.len(), day_hits_vec.len());

    let mut conversation_hits = if owner_view {
        owner_conversation_hits(journal_root, &day_hits_vec)
    } else {
        BTreeMap::new()
    };
    let mut activities = if owner_view {
        activity_hits(journal_root, &day_hits_vec)
    } else {
        BTreeMap::new()
    };
    let mut experiences = if owner_view {
        experience_hits(journal_root, &day_hits_vec)
    } else {
        BTreeMap::new()
    };
    let mut noted = BTreeMap::new();
    let mut named = BTreeMap::new();
    let days_on_page = page.len();
    let mut day_results = Vec::new();
    let mut folded_in_all = 0_u64;
    let mut dropped_in_all = 0_u64;
    let mut source_checks = std::collections::BTreeMap::new();
    let mut projections = if owner_view && locale != ENGLISH {
        localized_hit_text(journal_root, &day_hits_vec, locale)
    } else {
        BTreeMap::new()
    };
    let facets = facets(journal_root);
    let has_memory_hits = day_hits_vec.iter().any(|(_, hits)| {
        hits.iter()
            .any(|hit| hit.metadata.stream.starts_with("agent-memory-"))
    });
    let memory_index = has_memory_hits
        .then(|| open_own_memory_index(journal_root, std::time::Duration::from_secs(1)).ok())
        .flatten();
    for ((day, total), (_hit_day, hits)) in page.into_iter().zip(day_hits_vec) {
        let mut said_already = BTreeMap::new();
        let (mut said_at, mut folded, mut dropped) = said_at.remove(&day).unwrap_or_default();
        // What was read, less what is folded or shown, is what was dropped.
        dropped += folded + hits.len() as u64;
        let results = hits
            .into_iter()
            .filter_map(|mut hit| {
                if !*source_checks.entry((hit.metadata.path.clone(), hit.metadata.source_digest.clone()))
                    .or_insert_with(|| owner_index.screen_text_hit_current(&hit)) {
                    return None;
                }
                let memory = if hit.metadata.stream.starts_with("agent-memory-") {
                    let connection = memory_index.as_ref()?;
                    Some(owner_memory_descriptor(
                        journal_root,
                        connection,
                        &hit.metadata.path,
                        &hit.metadata.stream,
                    )?)
                } else {
                    None
                };
                let mut projected = projections.remove(&hit.row_id);
                for text in [Some(&mut hit.text), projected.as_mut()].into_iter().flatten() {
                    introduce_speakers(text, activities.get(&hit.row_id));
                }
                // A possible name's row holds the name its person had when it was
                // saved. It's found by that name and shown with the one they have now.
                if let Some(entry) =
                    possible_names.indexed(&hit.metadata.path, hit.metadata.idx, &hit.text)
                {
                    use solstone_core_format::content::possible_names::possible_name_label_for_locale as label;
                    projected = projected.map(|_| label(&entry.name, locale));
                    hit.text = label(&entry.name, ENGLISH);
                }
                // Read the hit as it was indexed. Fetching today's Sense
                // record here could show different names from the ones that matched.
                let is_sense_list = hit.metadata.path.ends_with("/talents/sense.md");
                let sense = if owner_view
                    && (is_sense_list || hit.metadata.path.ends_with("/talents/sense.json"))
                {
                    solstone_core_format::content::owner_sense_text(&hit.text)
                } else {
                    None
                };
                let display_text = if owner_view
                    && solstone_core_format::content::is_facet_entity_path(&hit.metadata.path)
                {
                    Cow::Owned(solstone_core_format::content::owner_facet_entity_excerpt(
                        projected.as_deref().unwrap_or(&hit.text),
                        locale,
                    ))
                } else if projected.is_none()
                    && let Some(sense) = sense.as_deref()
                {
                    Cow::Borrowed(sense)
                } else if owner_view {
                    Cow::Owned(owner_entry_text(
                        &hit.metadata.path,
                        &hit.text,
                        projected.as_deref(),
                        locale,
                    ))
                } else {
                    search_display_text(&hit.metadata.path, &hit.text)
                };
                let location = owner_view && owner_text::is_location_day(&hit.metadata.path);
                // Its own time, when it stands for others at the same place.
                let place_time = said_at
                    .get(&hit.row_id)
                    .filter(|at| location && at.len() > 1)
                    .map(|at| at[0].time.clone());
                let display_text = if location {
                    let display_text = if place_time.is_some() {
                        place_of_many(&hit.text, display_text)
                    } else {
                        display_text
                    };
                    location_excerpt(&hit.text, display_text, &words)
                } else if owner_view {
                    owner_excerpt(&hit.metadata.path, display_text, &words)
                } else {
                    display_text
                };
                // Two outputs of one moment can say the same thing.
                if owner_view
                    && let Some(said) = said_in_moment(&hit.metadata.path, &display_text)
                {
                    match said_already.entry(said) {
                        std::collections::btree_map::Entry::Vacant(first) => {
                            first.insert(hit.row_id);
                        }
                        std::collections::btree_map::Entry::Occupied(shown) => {
                            folded += 1;
                            // The one that is shown takes its other times too.
                            let times = said_at.remove(&hit.row_id).unwrap_or_default();
                            said_at.entry(*shown.get()).or_default().extend(times);
                            return None;
                        }
                    }
                }
                let agent_label = if sense.is_some() {
                    if is_sense_list { text(locale, "journal.window.search.hit.names") } else { String::new() }
                } else {
                    agent_label_for_locale(locale, &hit.metadata.agent)
                };
                let shown_record = projected.as_deref().unwrap_or(&hit.text);
                let readable = readable_record(shown_record);
                // Nothing more to read: the card has every word of the entry.
                let whole = owner_view
                    && !location
                    && readable.is_none()
                    && hit.metadata.agent != "experience"
                    && strip_line_markers(&display_text).split_whitespace().count()
                        <= EXCERPT_WORDS;
                // Fresh-eyes 3 #3: when the readable sentences hold no match
                // the stored record becomes the excerpt, and sending it again
                // as `record` printed the same JSON twice on one card.
                let experience = (owner_view && hit.metadata.agent == "experience")
                    .then(|| experience_excerpt(&display_text, &words)).flatten();
                let activity = (owner_view && is_activity_path(&hit.metadata.path))
                    .then(|| owner_activity(shown_record, locale));
                let (mut excerpt, excerpt_is_record, times) = if let Some((excerpt, times)) = experience {
                    (excerpt, true, times)
                } else {
                    let (excerpt, raw) = excerpt_html(&display_text, readable.as_ref(), &words, owner_view);
                    (excerpt, raw, None)
                };
                // Only a line stored beside the activity matched, so it says why.
                if let Some(activity) = &activity
                    && !excerpt.contains("<strong>")
                    && let Some(line) = activity
                        .beside
                        .iter()
                        .map(|line| highlight(line, &words))
                        .find(|line| line.contains("<strong>"))
                {
                    excerpt = format!("{excerpt} \u{b7} {line}");
                }
                let week_url = week_link(
                    journal_root,
                    &hit.metadata.agent,
                    &hit.metadata.day,
                    &hit.metadata.path,
                );
                let mut hit_obj = json!({
                    "id": hit.id,
                    "entry_id": hit.row_id,
                    "day": hit.metadata.day,
                    "agent": hit.metadata.agent,
                    "agent_label": agent_label,
                    "facet": hit.metadata.facet,
                    "facet_title": facets.get(&hit.metadata.facet).map_or(&hit.metadata.facet, |facet| &facet.title),
                    "text": excerpt,
                    "ts": readable.as_ref().and_then(|record| record.ts),
                    "record": readable
                        .as_ref()
                        .filter(|_| !excerpt_is_record)
                        .map(|_| cap_words(shown_record)),
                    "stream": hit.metadata.stream,
                    "path": hit.metadata.path,
                    "idx": hit.metadata.idx,
                    "score": hit.score,
                });
                if location && let Some(key) = location_key(&hit) {
                    hit_obj["location_key"] = Value::String(key);
                }
                // Corrections can change row ordinals. The segment reader
                // resolves today's evidence without trusting an old ordinal.
                if purchase_segment(&hit.metadata.path) {
                    hit_obj["entry_id"] = Value::Null;
                }
                if let Some(item)=solstone_core_import::bluesky::reader::search_summary(journal_root,&hit.metadata.path) {
                    hit_obj["social_item"]=item;
                }
                if let Some((id, _)) = solstone_core_format::content::segment_items::coordinate(&hit.metadata.path) {
                    let mut parts = hit.metadata.path.trim_start_matches("chronicle/").split('/');
                    if let (Some(day), Some(stream), Some(key)) = (parts.next(), parts.next(), parts.next())
                        && solstone_core_format::content::segment_items::thinking_waits_for_attachments(stream)
                    {
                        hit_obj["attachment_url"] = json!(format!("/app/memories/{day}?stream={stream}&item={id}#{key}/transcript"));
                    }
                }
                if let Some((item, message)) = conversation_hits.remove(&hit.row_id) {
                    hit_obj["conversation_item"] = item;
                    if let Some(mut message) = message {
                        if let Some(snippet) = message.as_object_mut().and_then(|fields|fields.remove("snippet")) { hit_obj["text"] = snippet; }
                        hit_obj["message"] = message;
                    }
                }
                if let Some(item) =
                    solstone_core_format::content::kinds::DashboardImportItem::from_file(&hit.metadata.path)
                {
                    hit_obj["item"] = json!(item);
                }
                if solstone_core_possible_names::is_possible_names_path(&hit.metadata.path) {
                    // Tentative: the journal's guess at who or what was meant.
                    hit_obj["possible_name"] = Value::Bool(true);
                }
                if let Some(times) = times {
                    hit_obj["experience_times"] = json!(times);
                }
                if owner_view
                    && let Some(time) =
                        place_time.or_else(|| moment_time(&hit.metadata.path, &hit.text))
                {
                    hit_obj["time"] = Value::String(time);
                }
                if let Some(start) = activity.and_then(|activity| activity.start) {
                    hit_obj["time"] = Value::String(format!("{start}:00"));
                }
                if let Some(activity) = activities.remove(&hit.row_id) {
                    hit_obj["activity_id"] = Value::String(activity.id);
                }
                if let Some(experience) = experiences.remove(&hit.row_id) {
                    hit_obj["experience"] = experience;
                }
                if owner_view && let Some((facet, folder)) = note_folder(&hit.metadata.path) {
                    let about = noted
                        .entry(hit.metadata.path.clone())
                        .or_insert_with(|| note_is_about(journal_root, facet, folder));
                    if let Some(entity) = about {
                        hit_obj["entity"] = entity.clone();
                    }
                }
                if owner_view && let Some(lines) = entity_lines(&hit.metadata.path, shown_record, locale) {
                    hit_obj["lines"] = lines.iter().map(|line| highlight(line, &words)).collect();
                }
                // A day's note names who it is about. It leads to them when
                // that name is one entity's and no other's.
                if owner_view && let Some(name) = noted_name(&hit.metadata.path, &hit.text) {
                    let about = named
                        .entry(name.to_owned())
                        .or_insert_with(|| named_entities(journal_root, owner_index, name));
                    if let [entity] = about.as_slice() {
                        hit_obj["entity"] = json!({"id": entity["id"], "name": entity["name"]});
                    }
                }
                if whole {
                    hit_obj["whole"] = Value::Bool(true);
                }
                if let Some(offset_ms) = hit.metadata.group_offset_ms {
                    let segment =
                        solstone_core_format::content::screen_text::screen_text_segment(&hit.metadata.path);
                    if let Some(segment) = segment {
                        hit_obj["segment"] = Value::String(segment.to_owned());
                    }
                    hit_obj["minute"] =
                        Value::String(solstone_core_format::content::screen_text::screen_text_minute(offset_ms));
                    // When it was on screen, on the recording device's clock.
                    if let Some(time) = segment.and_then(|segment| {
                        solstone_core_format::content::screen_text::screen_text_clock(segment, offset_ms)
                    }) {
                        hit_obj["time"] = Value::String(time);
                    }
                }
                if hit.metadata.path.ends_with("/glow.json"){
                    glow_hit(&mut hit_obj,&hit.metadata.path,&hit.text,&words,locale,owner_view)?;
                }
                if let Some((creation_label, origin)) = memory {
                    hit_obj["creation_label"] = Value::String(creation_label);
                    hit_obj["origin"] = origin;
                }
                if let (Some(url), Value::Object(map)) = (week_url, &mut hit_obj) {
                    map.insert("week_url".to_string(), Value::String(url));
                }
                Some((hit.row_id, hit_obj))
            })
            .collect::<Vec<_>>();
        dropped -= folded + results.len() as u64;
        let results = results
            .into_iter()
            .take(request.limit)
            .map(|(row, mut hit)| {
                let also = said_at.remove(&row).map(other_times).unwrap_or_default();
                if !also.is_empty() {
                    hit["also"] = also
                        .into_iter()
                        .map(|at| {
                            let mut link = json!({"time": at.time, "path": at.path});
                            if let Some(offset) = at.group_offset_ms {
                                link["minute"] = Value::String(
                                    solstone_core_format::content::screen_text::screen_text_minute(
                                        offset,
                                    ),
                                );
                            }
                            if let Some(key) = at.location_key {
                                link["location_key"] = Value::String(key);
                            }
                            link
                        })
                        .collect();
                }
                if let Some(beside) = beside.remove(&row) {
                    hit["also_matched"] = Value::String(kinds(locale, &beside));
                }
                hit
            })
            .collect::<Vec<_>>();
        let total = total.saturating_sub(folded + dropped);
        folded_in_all += folded;
        dropped_in_all += dropped;
        if results.is_empty() && total == 0 {
            continue;
        }
        day_results.push(json!({
            "day": day,
            "date": format_date(&day),
            "total": total,
            "showing": results.len(),
            "results": results,
        }));
    }
    let total = total.saturating_sub(dropped_in_all);
    // With every day on this page, the count at the top is the days' own.
    let total = if days_on_page == total_days {
        total.saturating_sub(folded_in_all)
    } else {
        total
    };
    let total_days = total_days - (days_on_page - day_results.len());
    let mut body = json!({
        "total": total,
        "total_days": total_days,
        "relaxed": filtered.relaxed,
        "days": day_results,
    });
    if filtered.degraded.is_some() && solstone_core_indexer_query::full_pass_working(journal_root) {
        body["rebuilding"] = Value::Bool(true);
    }
    if owner_view && offset == 0 && !transactions {
        let named = named_entities(journal_root, owner_index, &request.query);
        if !named.is_empty() {
            body["entities"] = Value::Array(named);
        }
    }
    axum::Json(body).into_response()
}

/// The entities whose name, or one of whose other names, is the whole query,
/// however plainly it is typed (Pho Thin for Phở Thìn) and with or without a
/// polite ending (田中さん). The index finds them and each entity's own record
/// decides, so one renamed, hidden or merged since it was indexed isn't
/// offered. Without a readable index entry there is nothing to offer.
fn named_entities(
    journal_root: &std::path::Path,
    owner_index: &OwnerIndex,
    query: &str,
) -> Vec<Value> {
    use solstone_core_entity_matching::{name_filter_key, polite_base_normalized};
    const SHOWN: usize = 3;
    let key = |name: &str| polite_base_normalized(&name_filter_key(name)).to_owned();
    let query = query.trim_matches('"').trim();
    let wanted = key(query);
    if wanted.is_empty() {
        return Vec::new();
    }
    // The name and other names lead an entry: `Name (Type)`, then all the others
    // on one line. A name can hold a comma, so it is compared part by part.
    let parts = |names: &str| names.split(',').map(key).collect::<Vec<_>>();
    let wanted_parts = parts(query);
    let leads = |entry: &str| {
        let mut lines = entry.lines();
        let name = lines.next().unwrap_or_default();
        let name = name.rsplit_once(" (").map_or(name, |(name, _)| name);
        key(name) == wanted
            || lines
                .next()
                .and_then(|line| line.strip_prefix("Also known as: "))
                .is_some_and(|names| {
                    parts(names)
                        .windows(wanted_parts.len())
                        .any(|run| run == wanted_parts)
                })
    };
    let mut named = owner_index
        .entities_mentioning(query)
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, entry)| leads(entry))
        .filter_map(|(id, _)| {
            let record = solstone_core_entity::read_entity_identity(journal_root, &id).ok()??;
            let record = record.value();
            if solstone_core_entity::entity_is_hidden(record) {
                return None;
            }
            let is_wanted = |name: &&str| key(name) == wanted;
            let name = record["name"].as_str()?;
            let other_name = if is_wanted(&name) {
                None
            } else {
                let names = record["aka"].as_array()?;
                Some(names.iter().filter_map(Value::as_str).find(is_wanted)?)
            };
            Some((
                other_name.is_some(),
                json!({
                    "id": id,
                    "name": name,
                    "type": record["type"].as_str(),
                    "other_name": other_name,
                }),
            ))
        })
        .collect::<Vec<_>>();
    named.sort_by_key(|(by_other_name, _)| *by_other_name);
    named.into_iter().take(SHOWN).map(|(_, row)| row).collect()
}

fn glow_hit(
    hit: &mut Value,
    path: &str,
    line: &str,
    words: &SearchedWords,
    locale: &str,
    owner_view: bool,
) -> Option<()> {
    let mut parts = path.trim_start_matches("chronicle/").split('/');
    let (day, stream, key) = (parts.next()?, parts.next()?, parts.next()?);
    if !solstone_core_format::GLOW_ENABLED
        || parts.next()? != "glow.json"
        || parts.next().is_some()
        || !stream
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return None;
    }
    let (prefix, content) = line.strip_prefix("[glow ")?.split_once("] ")?;
    let (clock, rest) = prefix.split_once(" +")?;
    let (offset, channel) = rest.split_once("ms ")?;
    let modality = match channel {
        "owner spoke" => "voice",
        "owner typed" => "typed",
        "owner tapped from watch" => "tapped",
        "front" | "rear" => channel,
        _ => return None,
    };
    hit["agent_label"] = json!(text(locale, "journal.window.search.glow.label"));
    hit["modality"] = json!(modality);
    hit["time"] = json!(clock);
    hit["at_ms"] = json!(offset.parse::<u64>().ok()?);
    hit["segment"] = json!(key);
    hit["stream"] = json!(stream);
    hit["glow_url"] = json!(format!("/app/memories/{day}?stream={stream}#{key}"));
    hit["text"] = json!(excerpt_html(content, None, words, owner_view).0);
    hit["record"] = Value::Null;
    hit.as_object_mut()?.remove("minute");
    Some(())
}

#[test]
fn glow_search_owner_hit() {
    let mut hit = json!({});
    let result = glow_hit(
        &mut hit,
        "20261212/phone_glow/235958_7/glow.json",
        "[glow 00:00:02 +4000ms owner typed] café <script>",
        &SearchedWords::of("café"),
        ENGLISH,
        true,
    );
    if !solstone_core_format::GLOW_ENABLED {
        assert!(
            result.is_none(),
            "glow_hit must return None when glow-dev is off"
        );
        return;
    }
    result.unwrap();
    assert_eq!(
        hit["agent_label"],
        text(ENGLISH, "journal.window.search.glow.label")
    );
    assert_eq!(
        hit["glow_url"],
        "/app/memories/20261212?stream=phone_glow#235958_7"
    );
    assert_eq!(hit["modality"], "typed");
    assert_eq!(hit["time"], "00:00:02");
    assert_eq!(hit["at_ms"], 4000);
    assert!(hit["record"].is_null());
    let text_val = hit["text"].as_str().unwrap();
    assert!(
        !text_val.contains("owner typed")
            && !text_val.contains("<script>")
            && text_val.contains("café")
    );

    let mut tapped_hit = json!({});
    glow_hit(
        &mut tapped_hit,
        "20261212/phone_watch_glow/235958_1/glow.json",
        "[glow 23:59:58 +0ms owner tapped from watch] i'm with Maya",
        &SearchedWords::of("Maya"),
        ENGLISH,
        true,
    )
    .unwrap();
    assert_eq!(tapped_hit["modality"], "tapped");
    assert_eq!(
        tapped_hit["glow_url"],
        "/app/memories/20261212?stream=phone_watch_glow#235958_1"
    );
    let tapped_text = tapped_hit["text"].as_str().unwrap();
    assert!(!tapped_text.contains("owner tapped from watch") && tapped_text.contains("Maya"));
}

fn owner_memory_descriptor(
    journal: &std::path::Path,
    connection: &rusqlite::Connection,
    path: &str,
    stream: &str,
) -> Option<(String, Value)> {
    let component = stream.strip_prefix("agent-memory-")?;
    let source_key = SourceKey::parse(format!("sha256:{component}")).ok()?;
    let parts = path
        .strip_prefix("chronicle/")
        .unwrap_or(path)
        .split('/')
        .collect::<Vec<_>>();
    let [day, path_stream, segment, note] = parts.as_slice() else {
        return None;
    };
    if *path_stream != stream || *note != "note.txt" {
        return None;
    }
    let coordinate = Coordinate {
        day: (*day).to_owned(),
        stream: stream.to_owned(),
        segment: (*segment).to_owned(),
    };
    let (bytes, origin, ready) = match read_original(journal, &source_key, &coordinate) {
        OriginalRead::Ready {
            bytes,
            origin,
            ready,
        } => (bytes, origin, ready),
        _ => return None,
    };
    let row = read_own_memory_row(connection, source_key.as_str(), path).ok()??;
    if !memory_row_matches_original(&row, &source_key, &coordinate, &bytes, &origin, &ready) {
        return None;
    }
    let origin_value = serde_json::to_value(&origin).ok()?;
    Some((origin.creation_label, origin_value))
}

#[derive(Default, Deserialize)]
struct AgentsQuery {
    day: Option<String>,
    segment: Option<String>,
    stream: Option<String>,
}

async fn agents_api(
    journal_root: PathBuf,
    Query(query): Query<AgentsQuery>,
    locale: &'static str,
) -> Response {
    let day = query.day.unwrap_or_else(|| today_day(&journal_root));
    if !is_day_key(&day) {
        return invalid_day(
            locale,
            text(locale, "journal.window.search.response.day.format"),
        );
    }
    let segment = none_if_blank(query.segment);
    let stream = none_if_blank(query.stream);
    if stream.is_some() && segment.is_none() {
        return stream_misplaced(locale);
    }
    match talent_outputs::list(
        &journal_root,
        &day,
        segment.as_deref(),
        stream.as_deref(),
        locale,
    ) {
        Ok(value) => axum::Json(value).into_response(),
        Err(refusal) => outputs_refused(locale, refusal),
    }
}

/// A stream only narrows a segment. It says nothing about a whole day or a path.
fn stream_misplaced(locale: &str) -> Response {
    invalid_value(
        locale,
        text(locale, "journal.window.search.response.stream.misplaced"),
    )
}

fn outputs_refused(locale: &str, refusal: talent_outputs::Refusal) -> Response {
    match refusal {
        talent_outputs::Refusal::Invalid(detail) => invalid_value(locale, detail),
        talent_outputs::Refusal::Outside(detail) => invalid_path(locale, detail),
        talent_outputs::Refusal::NotFound => file_not_found(
            locale,
            text(locale, "journal.window.search.response.read.agent.absent"),
        ),
        talent_outputs::Refusal::Unreadable(detail) => file_read_failed(locale, detail),
    }
}

#[derive(Deserialize)]
struct EntryQuery {
    path: String,
    idx: i64,
    entry_id: i64,
}

async fn entry_api(
    journal_root: PathBuf,
    Query(query): Query<EntryQuery>,
    locale: &'static str,
) -> Response {
    entry_response(journal_root, query, locale, true).await
}

/// The day, stream and segment key of the moment a file was recorded in. An
/// older journal's segments sit right under their day.
fn moment(path: &str) -> Option<(&str, Option<&str>, &str)> {
    let mut parts = path.strip_prefix("chronicle/").unwrap_or(path).split('/');
    let day = parts.next().filter(|day| is_day_key(day))?;
    // A segment's folder can carry more than its key.
    let is_key = |name: &str| {
        solstone_core_format::segment::segment_key(name).is_some_and(|key| name.starts_with(&key))
    };
    let first = parts.next()?;
    let second = parts.next()?;
    if parts.next().is_some() && is_key(second) {
        Some((day, Some(first), second))
    } else {
        is_key(first).then_some((day, None, first))
    }
}

/// When an entry happened on the recording device's clock: a spoken line's own
/// time, else its moment's start. An import's key can be a stand-in for a time
/// its source never gave, and a saved memory isn't a moment.
fn moment_time(path: &str, text: &str) -> Option<String> {
    let (_, stream, key) = moment(path)?;
    if let Some((time, _)) = spoken_line(path, text) {
        return Some(time.to_owned());
    }
    if stream.is_some_and(|name| name.starts_with("import.") || name.starts_with("agent-memory-")) {
        return None;
    }
    let clock = solstone_core_format::segment::segment_parse(key)?.clock()?;
    Some(clock.strftime("%H:%M:%S").to_string())
}

/// A spoken line's time and its words, from `[HH:MM:SS] words`.
fn spoken_line<'a>(path: &str, text: &'a str) -> Option<(&'a str, &'a str)> {
    if !path.ends_with("audio.jsonl") {
        return None;
    }
    let (time, words) = text.strip_prefix('[')?.split_once(']')?;
    let clock = time.len() == 8
        && time.bytes().enumerate().all(|(at, byte)| {
            if matches!(at, 2 | 5) {
                byte == b':'
            } else {
                byte.is_ascii_digit()
            }
        });
    let words = words.trim_start();
    (clock && !words.is_empty()).then_some((time, words))
}

/// Leave the renderer's facet line and moment timestamps out of the excerpt.
/// Keep the title even when the matching passage is late in the story.
/// As on the Experiences page, use the wall clock in the stored timestamp.
fn experience_excerpt(
    text: &str,
    searched: &SearchedWords,
) -> Option<(String, Option<[String; 2]>)> {
    let (heading, rest) = text.strip_prefix("# ")?.split_once('\n')?;
    let (meta, story) = rest.split_once('\n').unwrap_or((rest, ""));
    let span = if let Some(facet) = meta.strip_prefix("Facet: ") {
        facet.split_once(" | Span: ").map(|(_, span)| span)
    } else {
        Some(meta.strip_prefix("Span: ")?)
    };
    let clock = |stamp: &str| {
        let time = stamp.split_once(['T', ' ']).map_or(stamp, |(_, time)| time);
        let hhmm = time.get(..5)?;
        let time = format!("{hhmm}:00").parse::<jiff::civil::Time>().ok()?;
        Some(time.strftime("%H%M%S").to_string())
    };
    let times = span.and_then(|span| {
        let (start, end) = span.split_once(" to ").unwrap_or((span, ""));
        Some([clock(start)?, clock(end).unwrap_or_default()])
    });
    let mut excerpt = highlight(heading, searched);
    if !story.trim().is_empty() {
        excerpt.push(' ');
        let mut words = story.to_owned();
        if let Some((summary, moments)) = story.rsplit_once("\nMoments:\n") {
            words = summary.to_owned();
            for line in moments.lines() {
                words.push('\n');
                words.push_str(moment_words(line).unwrap_or(line));
            }
        }
        excerpt.push_str(&highlight(&words, searched));
    }
    Some((excerpt, times))
}

/// Strip only a timed bullet in the generated list. Ordinary dates and
/// other uses of "to" in the summary and the moment itself stay intact.
fn moment_words(line: &str) -> Option<&str> {
    let (range, words) = line.strip_prefix("- ")?.split_once(": ")?;
    let (start, end) = range.split_once(" to ")?;
    for stamp in [start, end] {
        if stamp.parse::<jiff::civil::DateTime>().is_err() && stamp.parse::<Timestamp>().is_err() {
            return None;
        }
    }
    Some(words)
}

/// What a card shows of an entry, without what the card says beside it or the
/// entry says twice: a topics list's own heading, and the facet lines of a
/// summary that repeat it. A line that repeats stays when only it matched.
fn owner_excerpt<'a>(path: &str, text: Cow<'a, str>, words: &SearchedWords) -> Cow<'a, str> {
    if path.ends_with("/talents/topics.md") {
        let topics = match text.split_once('\n') {
            Some((heading, rest)) if heading.starts_with('#') && !rest.trim().is_empty() => {
                rest.trim_start().to_owned()
            }
            _ => return text,
        };
        return Cow::Owned(topics);
    }
    if !path.ends_with("/talents/sense.json") {
        return text;
    }
    let once = without_facet_labels(&text, false);
    let shown = |text: &str| highlight(text, words).contains("<strong>");
    if once.is_empty() || (!shown(&once) && shown(&text)) {
        return Cow::Owned(without_facet_labels(&text, true));
    }
    Cow::Owned(once)
}

/// A summary's text without its facets heading and how sure each facet is. The
/// heading is the only one left in it, in whichever language it is shown.
fn without_facet_labels(text: &str, repeats: bool) -> String {
    let summary = text.lines().next().unwrap_or_default().trim();
    let mut facets = false;
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.starts_with("### ") {
            facets = true;
            continue;
        }
        let Some(item) = line.strip_prefix("- ").filter(|_| facets) else {
            facets &= line.trim().is_empty();
            lines.push(line.to_owned());
            continue;
        };
        let item = [" (high)", " (medium)", " (low)"]
            .iter()
            .find_map(|level| item.strip_suffix(level))
            .unwrap_or(item);
        let activity = item.split_once(": ").map_or(item, |(_, activity)| activity);
        if repeats || !summary.contains(activity.trim()) {
            lines.push(format!("- {item}"));
        }
    }
    lines.join("\n").trim().to_owned()
}

/// What a match says and when, to find the others on its day that say the same:
/// from the same source at any time, or in the same moment. Only one with a time
/// of its own can be told as another time, so one without stands for its moment.
fn said_by(hit: &SearchHit, searched: &SearchedWords) -> Option<Said> {
    let SearchMetadata {
        path,
        agent,
        stream,
        facet,
        ..
    } = &hit.metadata;
    // What the owner typed or said to a glow stays an entry of its own.
    if path.ends_with("/glow.json") {
        return None;
    }
    // Each row is the day's summary written again, so they are drafts of one.
    if path.ends_with("/talents/pulse.jsonl") {
        return Some(Said {
            keys: vec![path.clone()],
            ..Said::default()
        });
    }
    if owner_text::is_location_day(path) {
        return said_at_place(hit);
    }
    let time = hit_clock(hit);
    // As the card reads, or two that look the same there are told apart here.
    let text = if path.ends_with("/talents/sense.md") || path.ends_with("/talents/sense.json") {
        solstone_core_format::content::owner_sense_text(&hit.text)
    } else {
        None
    };
    let text = text.map_or_else(
        || Cow::Owned(owner_entry_text(path, &hit.text, None, ENGLISH)),
        Cow::Owned,
    );
    let words = said_words(&owner_excerpt(path, text, searched));
    let mut keys = Vec::new();
    if time.is_some() && !words.is_empty() {
        keys.push(format!("{agent}\0{stream}\0{facet}\0{words}"));
    }
    if let Some((moment, words)) = said_in_moment(path, &words) {
        keys.push(format!("{moment}\0{words}"));
    }
    let moment = one_moment(path);
    (!keys.is_empty() || moment.is_some()).then_some(Said {
        keys,
        time,
        moment,
        location_key: None,
    })
}

/// What a day's places say of one place is one result. Each time there opens
/// its own row of the map.
fn said_at_place(hit: &SearchHit) -> Option<Said> {
    let at = location_day::whereabouts(location_line(&hit.text)?)?;
    Some(Said {
        keys: vec![format!("{}\0{}", hit.metadata.path, at.place)],
        time: Some(format!("{}:00", at.clock)),
        location_key: location_key(hit),
        ..Said::default()
    })
}

/// The moment an entry was kept in, when that moment is one result: what the
/// journal wrote about it, and the lines it heard or saw there.
///
/// Those say what one stretch of time was, and all of them open at that moment.
/// Whatever arrived there as a thing of its own stays a result of its own and
/// has nothing folded into it: a message, a post, a purchase, a document, a
/// note, a page that was read. So do the lines of a longer recording, which can
/// be about many things.
fn one_moment(path: &str) -> Option<String> {
    use solstone_core_format::{
        content::{is_audio_transcript_path, screen_text::is_screen_text_path},
        segment::segment_start_and_length,
    };
    /// Capture closes a moment every five minutes, give or take.
    const CAPTURED_SECONDS: u64 = 360;
    let (day, stream, key) = moment(path)?;
    let captured = is_screen_text_path(path) || is_audio_transcript_path(path);
    let one = if captured {
        segment_start_and_length(key).is_some_and(|(_, seconds)| seconds <= CAPTURED_SECONDS)
    } else {
        // Each entry of the first is a document. A possible name is a guess.
        path.contains(&format!("/{key}/talents/"))
            && !path.ends_with("/documents.json")
            && !solstone_core_possible_names::is_possible_names_path(path)
    };
    one.then(|| format!("{day}/{}/{key}", stream.unwrap_or_default()))
}

/// The kinds of entry a card stands for beside its own, best match first and
/// each once, in the words the page has for them.
fn kinds(locale: &str, beside: &[(String, String)]) -> String {
    let mut kinds = Vec::new();
    for (agent, path) in beside {
        let kind = match path.rsplit('/').next() {
            Some("sense.md") => text(locale, "journal.window.search.hit.names"),
            Some("sense.json") => text(locale, "journal.window.search.agent.pulse"),
            _ => agent_label_for_locale(locale, agent),
        };
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    list(locale, &kinds)
}

/// An activity's entry, with each numbered speaker introduced as the activity
/// itself does. It stays as written where the owner changed what the activity
/// says, and where it isn't certain which one it is.
fn introduce_speakers(text: &mut String, activity: Option<&EntryActivity>) {
    if activity.is_some_and(|activity| !activity.edited)
        && let Cow::Owned(shown) = solstone_core_format::talent_display::numbered_speech_shown(text)
    {
        *text = shown;
    }
}

/// The activity each hit was written from, where that is certain.
fn activity_hits(
    root: &std::path::Path,
    days: &[(String, Vec<SearchHit>)],
) -> BTreeMap<i64, EntryActivity> {
    let mut files = BTreeMap::new();
    for hit in days.iter().flat_map(|(_, hits)| hits) {
        if is_activity_path(&hit.metadata.path) {
            files
                .entry(hit.metadata.path.as_str())
                .or_insert_with(BTreeMap::new)
                .insert(hit.metadata.idx, hit);
        }
    }
    files
        .into_iter()
        .flat_map(|(path, hits)| {
            entry_activities(
                root,
                path,
                hits.iter().map(|(idx, hit)| (*idx, hit.text.as_str())),
            )
            .into_iter()
            .filter_map(|(idx, activity)| Some((hits.get(&idx)?.row_id, activity)))
            .collect::<Vec<_>>()
        })
        .collect()
}

/// The times beside a card's own, which comes first in `said_at`. A card names
/// minutes, so each minute is named once.
fn other_times(said_at: Vec<SaidAt>) -> Vec<SaidAt> {
    let minute = |time: &str| time.get(..5).unwrap_or(time).to_owned();
    let mut named = std::collections::BTreeSet::new();
    let mut times: Vec<_> = said_at
        .into_iter()
        .filter(|at| named.insert(minute(&at.time)))
        .skip(1)
        .collect();
    times.sort();
    times
}

/// When a hit was said or on screen, on the recording device's clock.
fn hit_clock(hit: &SearchHit) -> Option<String> {
    use solstone_core_format::content::screen_text::{screen_text_clock, screen_text_segment};
    let path = &hit.metadata.path;
    hit.metadata
        .group_offset_ms
        .and_then(|offset_ms| screen_text_clock(screen_text_segment(path)?, offset_ms))
        .or_else(|| moment_time(path, &hit.text))
}

/// Text as it reads aloud, to tell whether two entries say the same.
fn said_words(text: &str) -> String {
    let words = strip_line_markers(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    words.trim_end_matches(['.', '\u{2026}']).to_owned()
}

/// What a moment's written output says, to tell one that says the same as
/// another of the same moment.
fn said_in_moment(path: &str, text: &str) -> Option<(String, String)> {
    let (day, stream, key) = moment(path)?;
    let (_, file) = path.rsplit_once('/')?;
    if !path.ends_with(&format!("/{key}/talents/{file}")) {
        return None;
    }
    let words = said_words(text);
    (!words.is_empty()).then(|| (format!("{day}/{}/{key}", stream.unwrap_or_default()), words))
}

fn purchase_segment(path: &str) -> bool {
    use solstone_core_format::content::transactions::{ROWS, SUMMARY};
    matches!(path.rsplit('/').next(), Some(ROWS | SUMMARY))
}

async fn entry_response(
    journal_root: PathBuf,
    query: EntryQuery,
    locale: &'static str,
    owner_display: bool,
) -> Response {
    if query.path.is_empty()
        || query.path.len() > 4096
        || query.idx < 0
        || query.entry_id <= 0
        || purchase_segment(&query.path)
    {
        return invalid_value(
            locale,
            text(locale, "journal.window.search.response.entry.invalid"),
        );
    }
    let path = query.path.clone();
    let result = tokio::task::spawn_blocking(move || {
        let display = owner_display
            && locale != ENGLISH
            && (is_display_document(std::path::Path::new(&query.path))
                || solstone_core_format::talent_display::indexed_path(&query.path)
                || solstone_core_format::structured_display::indexed_path(&query.path)
                || OwnerDisplay::calendar(&query.path));
        let (mut entry, stamp) = if display {
            read_owner_entry_for_display(
                &journal_root,
                &query.path,
                query.idx,
                query.entry_id,
                MAX_BYTES,
            )?
        } else {
            (
                read_indexed_entry(
                    &journal_root,
                    QueryBoundary::Owner,
                    &query.path,
                    query.idx,
                    query.entry_id,
                    MAX_BYTES,
                )?,
                None,
            )
        };
        let activity = entry
            .content()
            .filter(|_| owner_display && is_activity_path(&query.path))
            .and_then(|text| {
                entry_activities(&journal_root, &query.path, [(query.idx, text)]).remove(&query.idx)
            });
        let projected = stamp.and_then(|stamp| {
            let display = OwnerDisplay::load(
                &journal_root,
                &query.path,
                &stamp,
                locale,
                DisplayUse::Record,
                std::iter::once(query.idx),
            )?;
            let english = entry.content()?;
            let mut text = display.get(query.idx, english)?.to_owned();
            introduce_speakers(&mut text, activity.as_ref());
            Some(owner_entry_text(&query.path, english, Some(&text), locale))
        });
        if let IndexedEntry::Found(text) | IndexedEntry::Reindexed(text) = &mut entry {
            introduce_speakers(text, activity.as_ref());
        }
        Ok::<_, IndexAccessError>((entry, projected))
    })
    .await;
    let shown = |projection: Option<String>, content: &str| match projection {
        Some(text) => text,
        None if owner_display => owner_entry_text(&path, content, None, locale),
        None => search_display_text(&path, content).into_owned(),
    };
    match result {
        Ok(Ok((IndexedEntry::Found(content), projection))) => {
            let content = shown(projection, &content);
            axum::Json(json!({"content": content})).into_response()
        }
        // The file was indexed again after the search. What sits at the same
        // place now is served, marked so it is not taken for the search's text.
        Ok(Ok((IndexedEntry::Reindexed(content), projection))) => {
            let content = shown(projection, &content);
            axum::Json(json!({"content": content, "reindexed_since_search": true})).into_response()
        }
        Ok(Ok((IndexedEntry::TooLarge, _))) => invalid_value(
            locale,
            text(locale, "journal.window.search.response.entry.large"),
        ),
        Ok(Ok((IndexedEntry::NotFound, _))) => file_not_found(
            locale,
            text(locale, "journal.window.search.response.entry.absent"),
        ),
        Ok(Err(_)) | Err(_) => file_read_failed(
            locale,
            text(locale, "journal.window.search.response.index.read.detail"),
        ),
    }
}

#[derive(Default, Deserialize)]
struct ReadQuery {
    path: Option<String>,
    idx: Option<i64>,
    entry_id: Option<i64>,
    agent: Option<String>,
    day: Option<String>,
    segment: Option<String>,
    stream: Option<String>,
    max_bytes: Option<u64>,
}

async fn read_api(
    journal_root: PathBuf,
    Query(query): Query<ReadQuery>,
    locale: &'static str,
) -> Response {
    if query.max_bytes.unwrap_or(MAX_BYTES) != MAX_BYTES {
        return invalid_value(
            locale,
            text(locale, "journal.window.search.response.read.bound"),
        );
    }
    let segment = none_if_blank(query.segment.clone());
    let stream = none_if_blank(query.stream);
    if stream.is_some() && (segment.is_none() || query.path.is_some()) {
        return stream_misplaced(locale);
    }
    if query.idx.is_some() || query.entry_id.is_some() {
        if query.agent.is_some() || query.day.is_some() || query.segment.is_some() {
            return invalid_path(
                locale,
                text(locale, "journal.window.search.response.read.mixed.entry"),
            );
        }
        let (Some(path), Some(idx), Some(entry_id)) = (query.path, query.idx, query.entry_id)
        else {
            return invalid_value(
                locale,
                text(locale, "journal.window.search.response.read.entry.fields"),
            );
        };
        return entry_response(
            journal_root,
            EntryQuery {
                path,
                idx,
                entry_id,
            },
            locale,
            false,
        )
        .await;
    }
    let rel = if let Some(path) = query.path {
        if query.agent.is_some() || query.day.is_some() || query.segment.is_some() {
            return invalid_path(
                locale,
                text(locale, "journal.window.search.response.read.mixed.file"),
            );
        }
        if path.starts_with("entity_search:") {
            return invalid_path(
                locale,
                text(locale, "journal.window.search.response.read.entity"),
            );
        }
        if has_index_suffix(&path) {
            return invalid_path(
                locale,
                text(locale, "journal.window.search.response.read.suffix"),
            );
        }
        path
    } else {
        let Some(agent) = query.agent.filter(|agent| !agent.is_empty()) else {
            return invalid_value(
                locale,
                text(locale, "journal.window.search.response.read.required"),
            );
        };
        let day = match query.day {
            Some(day) => day,
            None if segment.is_none()
                && matches!(agent.as_str(), "briefing" | "morning_briefing") =>
            {
                default_briefing_day(&journal_root, &today_day(&journal_root))
            }
            None => today_day(&journal_root),
        };
        if !is_day_key(&day) {
            return invalid_day(
                locale,
                text(locale, "journal.window.search.response.day.format"),
            );
        }
        match talent_outputs::find(
            &journal_root,
            &agent,
            &day,
            segment.as_deref(),
            stream.as_deref(),
            locale,
        ) {
            Ok(path) => path,
            Err(refusal) => return outputs_refused(locale, refusal),
        }
    };
    match read_text(&journal_root, &rel) {
        Ok(content) => axum::Json(json!({"path": rel, "content": content})).into_response(),
        Err(JournalReadError::Path(detail)) => invalid_path(locale, detail),
        Err(JournalReadError::NotFound) => file_not_found(
            locale,
            text(locale, "journal.window.search.response.read.file.absent"),
        ),
        Err(JournalReadError::TooLarge(detail)) => invalid_value(locale, detail),
        Err(JournalReadError::Encoding(detail)) => file_read_failed(locale, detail),
        Err(JournalReadError::Io) => file_read_failed(
            locale,
            text(locale, "journal.window.search.response.read.failed"),
        ),
    }
}

fn default_briefing_day(journal_root: &std::path::Path, today: &str) -> String {
    if let Ok(days) = solstone_core_journal_io::day_dirs(journal_root) {
        let mut keys: Vec<String> = days
            .into_keys()
            .filter(|day| day.as_str() <= today)
            .collect();
        keys.sort_unstable();
        if let Some(day) = keys.into_iter().rev().find(|day| {
            solstone_core_format::briefing::load_morning_briefing(journal_root, day).is_some()
        }) {
            return day;
        }
    }
    let yesterday = solstone_core_time::parse_day(today)
        .and_then(|date| date.yesterday().ok())
        .map(solstone_core_time::day_key);
    for candidate in [Some(today.to_owned()), yesterday.clone()]
        .into_iter()
        .flatten()
    {
        if talent_outputs::find(journal_root, "briefing", &candidate, None, None, ENGLISH).is_ok() {
            return candidate;
        }
    }
    yesterday.unwrap_or_else(|| today.to_owned())
}

fn day_range(
    from: Option<&str>,
    to: Option<&str>,
    locale: &str,
) -> Result<(Option<String>, Option<String>), String> {
    let from = parse_day_bound("day_from", from, locale)?;
    let to = parse_day_bound("day_to", to, locale)?;
    if from
        .as_ref()
        .zip(to.as_ref())
        .is_some_and(|(from, to)| from > to)
    {
        return Err(text(locale, "journal.window.search.response.date.reverse"));
    }
    Ok((from, to))
}

fn parse_day_bound(
    name: &str,
    value: Option<&str>,
    locale: &str,
) -> Result<Option<String>, String> {
    let value = value.unwrap_or("").trim();
    if value.is_empty() || matches!(value, "00000000" | "99999999") {
        return Ok(None);
    }
    if !is_day_key(value) {
        return Err(strings(
            locale,
            "journal.window.search.response.date.format",
            [("field", name)],
        ));
    }
    solstone_core_time::parse_day(value).ok_or_else(|| {
        strings(
            locale,
            "journal.window.search.response.date.real",
            [("field", name)],
        )
    })?;
    Ok(Some(value.to_owned()))
}

fn in_range(day: &str, from: Option<&str>, to: Option<&str>) -> bool {
    from.is_none_or(|from| day >= from) && to.is_none_or(|to| day <= to)
}

fn none_if_blank(value: Option<String>) -> Option<String> {
    value.and_then(|value| (!value.trim().is_empty()).then(|| value.trim().to_owned()))
}

/// Today in the journal's owner zone.
fn today(journal: &std::path::Path) -> Date {
    Timestamp::now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .date()
}

fn today_day(journal: &std::path::Path) -> String {
    solstone_core_time::day_key(today(journal))
}

struct Facet {
    title: String,
}

/// An empty answer to a facet or agent the journal has none of reads as an
/// empty journal. Only on that empty answer, name the value and the ones that
/// exist, so a mistyped filter is never reported as "nothing happened".
fn unknown_filter(
    journal_root: &std::path::Path,
    request: &SearchRequest,
    locale: &str,
) -> Option<String> {
    if let Some(facet) = request.facet.as_deref() {
        let known = facets(journal_root);
        if !known.contains_key(facet) {
            let names = known.keys().map(String::as_str).collect::<Vec<_>>();
            return Some(strings(
                locale,
                "journal.window.search.response.filter.facet",
                [("name", facet), ("available", &names.join(", "))],
            ));
        }
    }
    if let Some(agent) = request.agent.as_deref() {
        let known = solstone_core_indexer_query::agents(journal_root, QueryBoundary::Owner).ok()?;
        if !known.iter().any(|name| name == agent) {
            return Some(strings(
                locale,
                "journal.window.search.response.filter.agent",
                [("name", agent), ("available", &known.join(", "))],
            ));
        }
    }
    None
}

fn facets(journal_root: &std::path::Path) -> BTreeMap<String, Facet> {
    // Declarations are read through the facets store, without changing
    // anything; one that is missing or damaged is left out.
    let mut facets = BTreeMap::new();
    for name in solstone_core_facets::list_facet_directories(journal_root).unwrap_or_default() {
        let Ok(Some(declaration)) =
            solstone_core_facets::observe_facet_declaration(journal_root, &name)
        else {
            continue;
        };
        let value = declaration.value();
        facets.insert(
            name.clone(),
            Facet {
                title: value["title"].as_str().unwrap_or(&name).to_owned(),
            },
        );
    }
    facets
}

fn format_date(day: &str) -> String {
    let date = Date::strptime("%Y%m%d", day).expect("indexed day is valid");
    let suffix = match date.day() % 100 {
        11..=13 => "th",
        _ => match date.day() % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    format!(
        "{} {} {}{}",
        date.strftime("%A"),
        date.strftime("%B"),
        date.day(),
        suffix
    )
}

/// A talent's name as the product writes it: lowercase words.
#[cfg(test)]
fn agent_label(agent: &str) -> String {
    agent_label_for_locale(ENGLISH, agent)
}

fn agent_label_for_locale(locale: &str, agent: &str) -> String {
    let key = agent.trim().to_ascii_lowercase();
    let id = match key.as_str() {
        "action" => Some("journal.window.search.agent.action"),
        "activity" => Some("journal.window.search.agent.activity"),
        "audio" => Some("journal.window.search.agent.audio"),
        "audio_transcript" => Some("journal.window.search.agent.audio.transcript"),
        "body" => Some("journal.window.search.agent.body"),
        "brief" => Some("journal.window.search.agent.brief"),
        "browser" => Some("journal.window.search.agent.browser"),
        "calendar" => Some("journal.window.search.agent.calendar"),
        "conversation_transcript" => Some("journal.window.search.agent.conversation.transcript"),
        "describe" => Some("journal.window.search.agent.describe"),
        "desktop_activity" => Some("journal.window.search.agent.desktop.activity"),
        "document_transcript" => Some("journal.window.search.agent.document.transcript"),
        "documents" => Some("journal.window.search.agent.documents"),
        "entity" => Some("journal.window.settings.trash.kind.label.entity.entity"),
        "entity:attached" => Some("journal.window.search.agent.entity.attached"),
        "entity:detected" => Some("journal.window.search.agent.entity.detected"),
        "event" => Some("journal.window.search.agent.event"),
        "event_transcript" => Some("journal.window.search.agent.event.transcript"),
        "experience" => Some("journal.window.year.source.or.date.unit.label.experience"),
        "flow" => Some("journal.window.search.agent.flow"),
        "granola" => Some("journal.window.search.agent.granola"),
        "image_transcript" => Some("journal.window.search.agent.image.transcript"),
        "import" => Some("journal.window.search.agent.import"),
        "imported" => Some("journal.window.search.agent.imported"),
        "location" => Some("journal.window.search.agent.location"),
        "memory" => Some("journal.window.search.agent.memory"),
        "morning_briefing" => Some("journal.window.search.agent.morning.briefing"),
        "note_transcript" => Some("journal.window.search.agent.note.transcript"),
        "objects" => Some("journal.window.search.agent.objects"),
        "observation" => Some("journal.window.search.agent.observation"),
        "possible_names" => Some("journal.window.search.agent.possible.names"),
        "protected_video" => Some("journal.window.search.agent.protected.video"),
        "pulse" => Some("journal.window.search.agent.pulse"),
        "reflection" => Some("journal.window.search.agent.reflection"),
        "screen" => Some("journal.window.search.agent.screen"),
        "screen_text" => Some("journal.window.search.agent.screen.text"),
        "screenshot_transcript" => Some("journal.window.search.agent.screenshot.transcript"),
        "sense" => Some("journal.window.search.agent.sense"),
        "session_review" => Some("journal.window.search.agent.session.review"),
        "story" => Some("journal.window.search.agent.story"),
        "topics" => Some("journal.window.search.agent.topics"),
        _ => None,
    };
    if let Some(id) = id {
        return text(
            solstone_core_convey_http::window_catalog::packaged_locale(Some(locale)),
            id,
        );
    }
    agent
        .split('_')
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn week_link(
    journal: &std::path::Path,
    agent: &str,
    day: &str,
    path: &str,
) -> Option<String> {
    if agent != "reflection" {
        return None;
    }
    let normalized = path.replace('\\', "/");
    let mut components = normalized.split('/').filter(|c| !c.is_empty());
    if components.next() != Some("reflections") || components.next() != Some("weekly") {
        return None;
    }
    if solstone_core_home::weekly::has_page(journal, day) {
        Some(format!("/app/home/week/{day}"))
    } else {
        None
    }
}

/// The human fields of a stored agent record, in the order a reader wants them.
///
/// G2-B04 read these on the client, out of the excerpt the server had already
/// sent. That excerpt is capped at 50 words with `...` appended, so any record
/// longer than 50 words no longer parsed as JSON and the whole readable path
/// silently stopped firing — the owner got braces, keys and a raw model id back
/// for exactly the records with the most to say. The record is read here, where
/// it is still whole, and the cap then applies to the sentences.
const RECORD_TEXT_FIELDS: [&str; 9] = [
    "headline",
    "summary_sentence",
    "full_details",
    "summary",
    "text",
    "body",
    "sentence",
    "message",
    "note",
];

/// The readable sentences and timestamp of a stored agent record.
struct ReadableRecord {
    text: String,
    ts: Option<i64>,
}

/// Read a stored `ts` however the record wrote it.
///
/// The indexer writes an integer, but a record carried in from an import can
/// hold the same value as a JSON float or as a string. The client this moved
/// off read it with `Number(record.ts)`, which took all three; reading only
/// `as_i64` here dropped the time off exactly those rows and the card then
/// showed no time at all. The float bound is the largest integer an f64 holds
/// exactly, which is the range `Number()` could carry.
fn record_ts(value: &Value) -> Option<i64> {
    if let Some(number) = value.as_i64() {
        return Some(number);
    }
    let number = match value {
        Value::Number(_) => value.as_f64(),
        Value::String(text) => {
            let text = text.trim();
            match text.parse::<i64>() {
                Ok(parsed) => return Some(parsed),
                Err(_) => text.parse::<f64>().ok(),
            }
        }
        _ => None,
    }?;
    if !number.is_finite() || number.abs() > 9_007_199_254_740_992.0 {
        return None;
    }
    Some(number as i64)
}

/// A stored `ts` is milliseconds on every record the indexer writes, but a
/// record carried in from an import can hold seconds. 1e11 is early 1973 read
/// as milliseconds and the year 5138 read as seconds, so no real journal
/// timestamp lands under it in milliseconds and a value below it is seconds.
fn record_millis(value: i64) -> Option<i64> {
    if value <= 0 {
        return None;
    }
    Some(if value < 100_000_000_000 {
        value * 1000
    } else {
        value
    })
}

/// Read a stored agent record's human sentences, or `None` when the text is not
/// one.
fn readable_record(text: &str) -> Option<ReadableRecord> {
    let raw = text.trim();
    if !raw.starts_with('{') || !raw.ends_with('}') {
        return None;
    }
    let record: Map<String, Value> = serde_json::from_str(raw).ok()?;
    let mut parts: Vec<String> = Vec::new();
    for field in RECORD_TEXT_FIELDS {
        let part = match record.get(field).and_then(Value::as_str) {
            Some(value) => value.trim(),
            None => continue,
        };
        if part.is_empty() {
            continue;
        }
        // A summary that already opens with the headline would say it twice.
        // Of two values where one contains the other, the longer one is the one
        // that carries everything the shorter one said (F-22).
        if let Some(index) = parts
            .iter()
            .position(|seen| seen.contains(part) || part.contains(seen.as_str()))
        {
            if part.len() > parts[index].len() {
                parts[index] = part.to_owned();
                // The replacement was only ever compared against the one part
                // it matched, so a fragment pushed earlier survives beside it
                // ("... at noon. noon"). Drop every part the longer value now
                // says (F-22).
                let mut cursor = 0;
                parts.retain(|seen| {
                    let keep = cursor == index || !part.contains(seen.as_str());
                    cursor += 1;
                    keep
                });
            }
            continue;
        }
        parts.push(part.to_owned());
    }
    if parts.is_empty() {
        return None;
    }
    // A headline rarely ends in a full stop, so joining on a bare space runs it
    // into the sentence that follows it.
    let mut sentences = String::new();
    for part in parts {
        if sentences.is_empty() {
            sentences.push_str(&part);
            continue;
        }
        if !sentences.ends_with(['.', '!', '?', '\u{2026}']) {
            sentences.push('.');
        }
        sentences.push(' ');
        sentences.push_str(&part);
    }
    Some(ReadableRecord {
        text: sentences,
        ts: record.get("ts").and_then(record_ts).and_then(record_millis),
    })
}

/// The excerpt cap: 50 words, with an ellipsis when there was more.
/// An excerpt flattens its chunk onto one line, so a markdown heading, bullet or quote marker at
/// the start of a line (a talent's `## Topics` over `- field versioning`) would print as literal
/// punctuation in the card. Only a marker that opens a line goes; the same characters inside a
/// line (`#balcony-beta`, `a - b`) are text and stay.
fn strip_line_markers(text: &str) -> String {
    text.lines()
        .map(|line| {
            let line = line.trim_start();
            let hashes = line.len() - line.trim_start_matches('#').len();
            if (1..=6).contains(&hashes) {
                let rest = &line[hashes..];
                if rest.is_empty() || rest.starts_with(char::is_whitespace) {
                    return rest.trim_start();
                }
            }
            ["- ", "* ", "+ ", "> "]
                .iter()
                .find_map(|marker| line.strip_prefix(marker))
                .map_or(line, str::trim_start)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const EXCERPT_WORDS: usize = 50;

fn cap_words(text: &str) -> String {
    let text = strip_line_markers(text);
    let mut value = text
        .split_whitespace()
        .take(EXCERPT_WORDS)
        .collect::<Vec<_>>()
        .join(" ");
    if text.split_whitespace().count() > EXCERPT_WORDS {
        value.push_str("...");
    }
    value
}

/// The excerpt the card shows, with the searched terms bolded, and whether
/// that excerpt is the stored record itself.
///
/// A row can match on a field the readable sentences never carry -- a tag, a
/// key, the model id -- and the readable excerpt then renders with nothing
/// bolded and no way to see why the row is there at all. When the readable
/// sentences hold no match and the stored record does, the record is what the
/// owner is shown; otherwise the sentences win, which is every ordinary hit.
///
/// The flag exists because the card also offers the record behind a "the
/// stored record" disclosure. On the row where the record *is* the excerpt,
/// that disclosure printed the same JSON a second time, so the caller drops it.
///
/// The owner's page shows the part around the match. Other callers keep the
/// opening words.
fn excerpt_html(
    raw: &str,
    readable: Option<&ReadableRecord>,
    words: &SearchedWords,
    owner_view: bool,
) -> (String, bool) {
    let highlight = if owner_view {
        highlight
    } else {
        highlight_opening
    };
    let Some(record) = readable else {
        return (highlight(raw, words), true);
    };
    let readable_excerpt = highlight(&record.text, words);
    if readable_excerpt.contains("<strong>") {
        return (readable_excerpt, false);
    }
    let raw_excerpt = highlight(raw, words);
    if raw_excerpt.contains("<strong>") {
        (raw_excerpt, true)
    } else {
        (readable_excerpt, false)
    }
}

// Screen text keeps literal Markdown bytes in the index. Other Markdown
// sources, including imported image descriptions, are decoded by the chunker.
// Undo one layer only for this family, before the HTML presentation boundary.
fn search_display_text<'a>(path: &str, text: &'a str) -> Cow<'a, str> {
    if !solstone_core_format::content::screen_text::is_screen_text_path(path) {
        return Cow::Borrowed(text);
    }
    // Each heading names the clock time it was seen, not its offset.
    let clocked = solstone_core_format::content::screen_text::screen_text_segment(path)
        .map(|segment| {
            solstone_core_format::content::screen_text::screen_text_with_clock(text, segment)
        })
        .unwrap_or(Cow::Borrowed(text));
    Cow::Owned(plain_text_from_literal(&clocked))
}

/// A day heading followed by one indexed bullet. Keep multi-line records intact.
fn location_line(chunk: &str) -> Option<&str> {
    let (_, line) = chunk.strip_prefix("# ")?.split_once("\n\n")?;
    (!line.is_empty() && !line.contains('\n')).then_some(line)
}

/// The row of its day's map that shows an entry of a day's places.
fn location_key(hit: &SearchHit) -> Option<String> {
    location_line(&hit.text).map(|line| location_day::search_key(&hit.metadata.day, line))
}

/// One run of readings standing for every entry at its place names the place
/// only: how many readings it was, and from what, isn't so of the rest.
fn place_of_many<'a>(original: &str, shown: Cow<'a, str>) -> Cow<'a, str> {
    let name = location_line(original)
        .and_then(location_day::whereabouts)
        .and_then(|at| at.read_in);
    match (name, shown.split_once("\n\n")) {
        (Some(name), Some((heading, _))) => Cow::Owned(format!("{heading}\n\n{name}")),
        _ => shown,
    }
}

// Keep the heading when it explains any part of the match in either language.
fn location_excerpt<'a>(
    original: &str,
    shown: Cow<'a, str>,
    words: &SearchedWords,
) -> Cow<'a, str> {
    let Some(line) = location_line(&shown) else {
        return shown;
    };
    let heading_matches = |s: &str| {
        s.split_once("\n\n")
            .is_some_and(|(heading, _)| !match_spans(heading, words).is_empty())
    };
    if heading_matches(original) || heading_matches(&shown) {
        shown
    } else {
        Cow::Owned(line.to_owned())
    }
}

/// An indexed entry as the owner reads it. The page says when beside it, on
/// the owner's clock, so a screen's own heading leaves the time out; a note on
/// a person or project leaves out where it is filed, and an activity what is
/// stored beside what it says. `shown` is the entry in the owner's language.
fn owner_entry_text(path: &str, english: &str, shown: Option<&str>, locale: &str) -> String {
    use solstone_core_format::content::{
        is_facet_entity_path, owner_facet_entity_text,
        screen_text::{
            is_screen_text_path, screen_text_clock, screen_text_segment,
            screen_text_without_offsets,
        },
    };
    let text = shown.unwrap_or(english);
    if is_facet_entity_path(path) {
        return owner_facet_entity_text(text, locale);
    }
    if path.starts_with("entity_search:") {
        return entity_in_owner_words(text, locale);
    }
    if note_folder(path).is_some() {
        return note_without_its_day(english).to_owned();
    }
    if is_activity_path(path) {
        return owner_activity(text, locale).text;
    }
    if owner_text::is_location_day(path) {
        return owner_text::with_clocks(english, text);
    }
    if owner_text::is_screen_account(path) {
        return owner_text::unescaped(text);
    }
    if let Some((_, words)) = spoken_line(path, text) {
        return words.to_owned();
    }
    if !is_screen_text_path(path) {
        return text.to_owned();
    }
    let timed = screen_text_segment(path)
        .and_then(|segment| screen_text_clock(segment, 0))
        .is_some();
    plain_text_from_literal(&if timed {
        screen_text_without_offsets(text)
    } else {
        Cow::Borrowed(text)
    })
}

/// An entity's own entry opens `Name (Type)`. The type reads in the owner's
/// words. What is stored, and what an agent reads, keeps its own.
fn entity_in_owner_words(entry: &str, locale: &str) -> String {
    let (first, rest) = entry.split_at(entry.find('\n').unwrap_or(entry.len()));
    match first
        .strip_suffix(')')
        .and_then(|line| line.rsplit_once(" ("))
    {
        Some((name, stored)) => format!("{name} ({}){rest}", entity_type_label(locale, stored)),
        None => entry.to_owned(),
    }
}

/// An entry about someone or something, as a card sets it out: the name on its
/// own line, then each thing said of it.
fn entity_lines(path: &str, entry: &str, locale: &str) -> Option<Vec<String>> {
    if solstone_core_format::content::is_facet_entity_path(path) {
        return Some(solstone_core_format::content::owner_facet_entity_lines(
            entry, locale,
        ));
    }
    path.starts_with("entity_search:").then(|| {
        entity_in_owner_words(entry, locale)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_owned)
            .collect()
    })
}

/// The name a facet's list gives an entry, `### Person: Ada`, as it is stored.
fn noted_name<'a>(path: &str, entry: &'a str) -> Option<&'a str> {
    solstone_core_format::content::is_facet_entity_path(path)
        .then(|| entry.trim_start().lines().next()?.split_once(": "))?
        .map(|(_, name)| name.trim())
}

/// A note as it was written. Its day is the one it is listed under.
fn note_without_its_day(note: &str) -> &str {
    solstone_core_format::content::parse_indexed_observation_day(note)
        .and_then(|_| note.rsplit_once("(observed:"))
        .map_or(note, |(said, _)| said.trim_end())
}

/// The facet and folder that hold the notes at this path, if it is one.
fn note_folder(path: &str) -> Option<(&str, &str)> {
    use solstone_core_format::content::{Family, resolve_spec};
    resolve_spec(path).filter(|spec| spec.family == Family::Observation)?;
    let mut parts = path.split('/');
    Some((parts.nth(1)?, parts.nth(1)?))
}

/// Whose notes a folder holds. Its link says, because a folder can keep the
/// name of someone since renamed or merged.
fn note_is_about(root: &std::path::Path, facet: &str, folder: &str) -> Option<Value> {
    let link = solstone_core_facets::facet_links::LinkDirs::for_facet(root, facet)
        .read_link(folder)
        .ok()??;
    let record = solstone_core_entity::read_entity_identity(root, &link.entity_id).ok()??;
    let record = record.value();
    if solstone_core_entity::entity_is_hidden(record) {
        return None;
    }
    Some(json!({"id": link.entity_id, "name": record["name"].as_str()?}))
}

/// The Experience each hit was written from, as its page is addressed. Search
/// lists an entry only while its file still has it in its place.
fn experience_hits(
    root: &std::path::Path,
    days: &[(String, Vec<SearchHit>)],
) -> BTreeMap<i64, Value> {
    use solstone_core_format::content::{Family, produce_chunks};
    const MAX_FILE_BYTES: usize = 32 * 1024 * 1024;
    let read = |path: &str| {
        let journal = JournalRoot::open(root).ok()?;
        let file = read_relative_file_bounded(&journal, std::path::Path::new(path), MAX_FILE_BYTES);
        let bytes = file.ok()??.bytes;
        let text = std::str::from_utf8(&bytes).ok()?;
        Some(produce_chunks(Family::Experience, path, text).chunks)
    };
    let mut files = BTreeMap::new();
    let mut found = BTreeMap::new();
    for hit in days.iter().flat_map(|(_, hits)| hits) {
        if hit.metadata.agent != "experience" {
            continue;
        }
        let path = hit.metadata.path.as_str();
        let written = files
            .entry(path)
            .or_insert_with(|| read(path).unwrap_or_default());
        let experience = usize::try_from(hit.metadata.idx)
            .ok()
            .and_then(|at| written.get(at))
            .filter(|chunk| chunk.content.trim() == hit.text.trim())
            .and_then(|chunk| {
                let field = |name| chunk.source.as_ref()?.get(name)?.as_str();
                Some(json!({
                    "id": field("id")?,
                    "facet": field("primary_facet").unwrap_or(&hit.metadata.facet),
                    "day": field("anchor_day").unwrap_or(&hit.metadata.day),
                }))
            });
        if let Some(experience) = experience {
            found.insert(hit.row_id, experience);
        }
    }
    found
}

enum OwnerDisplay {
    Document(IndexedDisplay),
    Chunks(solstone_core_format::localized_chunks::LocalizedChunks),
    Calendar(IndexedCalendarDisplay),
}

impl OwnerDisplay {
    fn calendar(path: &str) -> bool {
        use solstone_core_format::content::{Family, resolve_spec};
        let rel = path.strip_prefix("chronicle/").unwrap_or(path);
        resolve_spec(rel).is_some_and(|spec| spec.family == Family::Calendar)
    }

    fn load(
        root: &std::path::Path,
        path: &str,
        stamp: &str,
        locale: &str,
        usage: DisplayUse,
        indices: impl Iterator<Item = i64>,
    ) -> Option<Self> {
        if solstone_core_format::talent_display::indexed_path(path) {
            solstone_core_format::talent_display::load(root, path, stamp, locale).map(Self::Chunks)
        } else if solstone_core_format::structured_display::indexed_path(path) {
            solstone_core_format::structured_display::load(root, path, stamp, locale)
                .map(Self::Chunks)
        } else if Self::calendar(path) {
            IndexedCalendarDisplay::load(root, path, stamp, locale, indices).map(Self::Calendar)
        } else {
            IndexedDisplay::load(root, path, stamp, locale, usage).map(Self::Document)
        }
    }

    fn get(&self, idx: i64, english: &str) -> Option<&str> {
        match self {
            Self::Chunks(display) => display.get(idx, english),
            Self::Calendar(display) => display.get(idx, english),
            Self::Document(display) => display.get(idx, english),
        }
    }
}

/// Keep only the requested rows between files; a terminal source can contain many other chunks.
fn localized_hit_text(
    root: &std::path::Path,
    days: &[(String, Vec<solstone_core_indexer_query::SearchHit>)],
    locale: &str,
) -> BTreeMap<i64, String> {
    let mut result = BTreeMap::new();
    let mut by_file = BTreeMap::new();
    for hit in days.iter().flat_map(|(_, hits)| hits) {
        if let Some(stamp) = hit.display_stamp.as_deref() {
            by_file
                .entry((hit.metadata.path.as_str(), stamp))
                .or_insert_with(Vec::new)
                .push(hit);
        }
    }
    for ((path, stamp), hits) in by_file {
        if let Some(display) = OwnerDisplay::load(
            root,
            path,
            stamp,
            locale,
            DisplayUse::SearchExcerpt,
            hits.iter().map(|hit| hit.metadata.idx),
        ) {
            for hit in hits {
                if let Some(text) = display.get(hit.metadata.idx, &hit.text) {
                    result.insert(hit.row_id, text.to_owned());
                }
            }
        }
    }
    result
}

/// Only a live turn whose indexed text still matches gets a passage link. Group by
/// file so a result page with many hits in one thread reads the file once.
fn owner_conversation_hits(
    root: &std::path::Path,
    days: &[(String, Vec<solstone_core_indexer_query::SearchHit>)],
) -> BTreeMap<i64, (Value, Option<Value>)> {
    use solstone_core_format::content::conversation;
    use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
    let mut result = BTreeMap::new();
    let mut files = BTreeMap::new();
    for hit in days.iter().flat_map(|(_, hits)| hits) {
        files
            .entry(&hit.metadata.path)
            .or_insert_with(Vec::new)
            .push(hit);
    }
    let journal = JournalRoot::open(root).ok();
    for (path, hits) in files {
        let rel = path.strip_prefix("chronicle/").unwrap_or(path);
        let Some((segment, name)) = rel.rsplit_once('/') else {
            continue;
        };
        let Some(item) = conversation::conversation_item(root, segment, name) else {
            continue;
        };
        let written = item.content_kind == Some("messages");
        let descriptor = json!(item);
        for hit in &hits {
            result.insert(hit.row_id, (descriptor.clone(), None));
        }
        if !written {
            continue;
        }
        let Some(file) = journal.as_ref().and_then(|root| {
            read_relative_file_bounded(
                root,
                &std::path::Path::new("chronicle").join(rel),
                16 * 1024 * 1024,
            )
            .ok()
            .flatten()
        }) else {
            continue;
        };
        let Ok(file) = std::str::from_utf8(&file.bytes) else {
            continue;
        };
        let Ok(records) = file
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(serde_json::from_str::<Map<String, Value>>)
            .collect::<Result<Vec<_>, _>>()
        else {
            continue;
        };
        let untimed = records
            .first()
            .and_then(|r| r.get("untimed"))
            .and_then(Value::as_bool)
            == Some(true);
        let stream = segment.split('/').nth(1).unwrap_or_default();
        let mut wanted = hits
            .into_iter()
            .map(|hit| (hit.metadata.idx, hit))
            .collect::<BTreeMap<_, _>>();
        for (idx, (turn, row)) in records
            .iter()
            .filter(|r| r.contains_key("start"))
            .enumerate()
            .filter(|(_, r)| {
                r.get("text")
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.is_empty())
            })
            .enumerate()
        {
            let Some(hit) = wanted.remove(&(idx as i64)) else {
                continue;
            };
            let Some(indexed) = conversation::indexed_message(row) else {
                continue;
            };
            if indexed.trim() != hit.text {
                continue;
            }
            let Some(mut message) = conversation::message_fields(stream, name, turn, row, untimed)
            else {
                continue;
            };
            let original = row["text"].as_str().unwrap_or_default();
            let prefix = row
                .get("speaker")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map_or(0, |s| s.len() + "**:** ".len());
            let trim = indexed.len() - indexed.trim_start().len();
            if let Some(span) = hit.match_spans.iter().find_map(|span| {
                let start = (span.start + trim).checked_sub(prefix)?;
                let end = (span.end + trim).checked_sub(prefix)?;
                (end <= original.len() && original.get(start..end) == hit.text.get(span.clone()))
                    .then_some(start..end)
            }) {
                message["offset"] = json!(span.start);
                message["snippet"] = Value::from(message_excerpt(original, span));
            }
            result.insert(hit.row_id, (descriptor.clone(), Some(message)));
            if wanted.is_empty() {
                break;
            }
        }
    }
    result
}

/// Keep the matched byte range intact. Prefer whole surrounding words inside
/// the context budget, leaving a clipped unbroken string visibly abbreviated.
fn message_excerpt(original: &str, span: std::ops::Range<usize>) -> String {
    let mut start = original.ceil_char_boundary(span.start.saturating_sub(100));
    let mut end = original.floor_char_boundary(span.end.saturating_add(180).min(original.len()));
    if start > 0
        && !original[..start].ends_with(char::is_whitespace)
        && let Some((at, space)) = original[start..span.start]
            .char_indices()
            .find(|(_, c)| c.is_whitespace())
    {
        start += at + space.len_utf8();
    }
    if end < original.len()
        && !original[end..].starts_with(char::is_whitespace)
        && let Some(at) = original[span.end..end].rfind(char::is_whitespace)
    {
        end = span.end + at;
    }
    format!(
        "{}{}<strong>{}</strong>{}{}",
        if start == 0 { "" } else { "… " },
        html_escape(&original[start..span.start]),
        html_escape(&original[span.clone()]),
        html_escape(&original[span.end..end]),
        if end == original.len() { "" } else { " …" }
    )
}

fn highlight(text: &str, words: &SearchedWords) -> String {
    let text = strip_line_markers(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    marked(&excerpt_around(&text, &match_spans(&text, words)), words)
}

fn highlight_opening(text: &str, words: &SearchedWords) -> String {
    marked(&cap_words(text), words)
}

/// The text as HTML, with the searched words marked.
fn marked(text: &str, words: &SearchedWords) -> String {
    let mut value = String::new();
    let mut cursor = 0;
    for (start, end) in match_spans(text, words) {
        value.push_str(&html_escape(&text[cursor..start]));
        value.push_str("<strong>");
        value.push_str(&html_escape(&text[start..end]));
        value.push_str("</strong>");
        cursor = end;
    }
    value.push_str(&html_escape(&text[cursor..]));
    value
}

/// Where the searched words show in the text, in order and never overlapping.
fn match_spans(text: &str, words: &SearchedWords) -> Vec<(usize, usize)> {
    let mut matches = words.spans(&text.replace(owner_text::CLOCK, ":"));
    owner_text::take_whole_times(text, &mut matches);
    matches.sort_unstable();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for (start, end) in matches {
        if let Some(last) = spans.last_mut()
            && start <= last.1
        {
            last.1 = last.1.max(end);
        } else {
            spans.push((start, end));
        }
    }
    spans
}

/// The part of a long entry a card shows: its opening, or the words around the
/// first match when the opening holds none.
fn excerpt_around(text: &str, spans: &[(usize, usize)]) -> String {
    const BEFORE: usize = 12;
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices(' ').map(|(at, _)| at + 1))
        .collect();
    if starts.len() <= EXCERPT_WORDS {
        return text.to_owned();
    }
    let opening = starts[EXCERPT_WORDS] - 1;
    let first = match spans.first() {
        Some(&(start, _)) if !spans.iter().any(|&(_, end)| end <= opening) => start,
        _ => return format!("{}...", &text[..opening]),
    };
    let word = starts.partition_point(|&start| start <= first) - 1;
    let from = word
        .saturating_sub(BEFORE)
        .min(starts.len() - EXCERPT_WORDS);
    let shown = match starts.get(from + EXCERPT_WORDS) {
        Some(end) => format!("{} \u{2026}", &text[starts[from]..end - 1]),
        None => text[starts[from]..].to_owned(),
    };
    if from == 0 {
        shown
    } else {
        format!("\u{2026} {shown}")
    }
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\"', "&quot;")
        .replace('\'', "&#x27;")
}

fn has_index_suffix(path: &str) -> bool {
    path.rsplit_once(':').is_some_and(|(_, suffix)| {
        !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
    })
}

fn asset(bytes: &'static [u8]) -> Response {
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(axum::body::Body::from(bytes))
        .expect("embedded search shell response")
}

fn invalid_day(locale: &str, detail: impl Into<String>) -> Response {
    error_envelope(
        "invalid_day",
        text(locale, "journal.window.search.response.invalid.day"),
        detail,
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}
fn invalid_value(locale: &str, detail: impl Into<String>) -> Response {
    error_envelope(
        "invalid_request_value",
        text(locale, "journal.window.search.response.invalid.value"),
        detail,
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}
fn invalid_path(locale: &str, detail: impl Into<String>) -> Response {
    error_envelope(
        "invalid_path",
        text(locale, "journal.window.search.response.invalid.path"),
        detail,
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}
fn file_not_found(locale: &str, detail: impl Into<String>) -> Response {
    error_envelope(
        "file_not_found",
        text(locale, "journal.window.search.response.file.not.found"),
        detail,
        StatusCode::NOT_FOUND,
    )
    .into_response()
}
fn file_read_failed(locale: &str, detail: impl Into<String>) -> Response {
    error_envelope(
        "file_read_failed",
        text(locale, "journal.window.search.response.file.read.failed"),
        detail,
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}
fn search_failed(error: &IndexAccessError, locale: &str) -> Response {
    // The reference publishes the underlying error text here, and `sol call journal search`
    // prints this body verbatim into a talent's context. Discarding it left an owner and a
    // talent unable to tell an absent index from a corrupt one. Every other refusal helper in
    // this file already carries a detail; this one was the outlier.
    //
    // G2-21: an `IndexAccessError` (absent, unreadable, locked, or empty index) is never the
    // caller's mistake, so it must not read as one. `solstone-core-entities`'s own search route
    // reaches the same conclusion for the identical error type
    // (`entity_search_index_access_failure` in `solstone-core-entities/src/router.rs`) and
    // answers every variant with 503, not 400. Match that: use `error.reason()` — already
    // documented as "stable machine-readable error reason for the CLI JSON envelope" — as the
    // reason code, and drop the "I" persona from the message; the detail (unchanged: the raw
    // `Display` text, which is what the CLI/talent path above depends on) still carries the
    // absent-vs-corrupt distinction.
    error_envelope(
        error.reason(),
        text(locale, "journal.window.search.response.search.failed"),
        error.to_string(),
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .into_response()
}

#[cfg(test)]
mod search_failure_detail_tests {
    use axum::body::to_bytes;

    use super::*;

    async fn body_json(response: Response) -> Value {
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        serde_json::from_slice(&bytes).expect("json body")
    }

    // The reference publishes the underlying error text with this refusal, and the
    // journal search command prints the response body verbatim into a talent's
    // context. A port answering an empty detail leaves an owner and a talent unable
    // to distinguish an absent index from a corrupt one.
    //
    // Caught in live validation against a running server, not by the frozen corpus:
    // no captured case reaches this branch, because the seeded journal has an index.
    // That is the coverage limit the corpus is meant to state rather than hide.
    #[tokio::test]
    async fn search_failure_carries_its_detail() {
        let error = IndexAccessError::Absent {
            path: PathBuf::from("/x/indexer/journal.sqlite"),
        };
        let response = search_failed(&error, ENGLISH);
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = body_json(response).await;
        assert_eq!(
            body["detail"],
            "journal index is absent: /x/indexer/journal.sqlite"
        );
        assert_eq!(body["reason_code"], "index_absent");
    }

    #[tokio::test]
    async fn search_failure_helper_accepts_a_detail_at_all() {
        // Guards the exact regression: the helper previously took no detail, and every
        // call site discarded its error with a wildcard match.
        let error = IndexAccessError::Unreadable {
            path: PathBuf::from("/x/indexer/journal.sqlite"),
            detail: "disk I/O error".into(),
        };
        let response = search_failed(&error, ENGLISH);
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = body_json(response).await;
        assert!(
            body["detail"]
                .as_str()
                .expect("detail string")
                .contains("disk I/O error")
        );
    }

    // G2-21: an intermittent index lock (concurrent write) previously surfaced as a plain
    // HTTP 400 with no detail, reading as the owner's mistake. It is a server-side,
    // typically transient condition, so it must not be a 400 and it must say why.
    #[tokio::test]
    async fn search_failure_reports_a_locked_index_as_retryable_not_a_client_error() {
        let error = IndexAccessError::Locked {
            path: PathBuf::from("/x/indexer/journal.sqlite"),
            detail: "database is locked".into(),
        };
        let response = search_failed(&error, ENGLISH);
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = body_json(response).await;
        assert_eq!(body["reason_code"], "index_locked");
        assert!(
            body["detail"]
                .as_str()
                .expect("detail string")
                .contains("database is locked")
        );
        // The refusal is server-side; it does not speak in the first person about the
        // owner's request.
        assert!(!body["error"].as_str().expect("error string").contains('I'));
    }

    #[tokio::test]
    async fn search_failure_distinguishes_reason_codes_by_error_variant() {
        for (error, reason) in [
            (
                IndexAccessError::Absent {
                    path: PathBuf::from("/x"),
                },
                "index_absent",
            ),
            (
                IndexAccessError::Empty {
                    path: PathBuf::from("/x"),
                },
                "empty_index",
            ),
        ] {
            let body = body_json(search_failed(&error, ENGLISH)).await;
            assert_eq!(body["reason_code"], reason, "{reason}");
        }
    }
}

#[cfg(test)]
mod highlight_phrase_tests {
    use super::*;

    fn highlight(text: &str, query: &str) -> String {
        super::highlight(text, &SearchedWords::of(query))
    }

    fn excerpt_html(
        raw: &str,
        readable: Option<&ReadableRecord>,
        query: &str,
        owner_view: bool,
    ) -> (String, bool) {
        super::excerpt_html(raw, readable, &SearchedWords::of(query), owner_view)
    }

    fn experience_excerpt(text: &str, query: &str) -> Option<(String, Option<[String; 2]>)> {
        super::experience_excerpt(text, &SearchedWords::of(query))
    }

    fn owner_excerpt<'a>(path: &str, text: Cow<'a, str>, query: &str) -> Cow<'a, str> {
        super::owner_excerpt(path, text, &SearchedWords::of(query))
    }

    #[test]
    fn a_message_excerpt_keeps_its_hit_and_trims_partial_context_words() {
        let text = format!(
            "{}For {}shelves {}afternoon",
            "é".repeat(80),
            "w ".repeat(49),
            "m ".repeat(88)
        );
        let start = text.find("shelves").unwrap();
        let excerpt = message_excerpt(&text, start..start + 7);
        assert!(excerpt.starts_with("… w "), "{excerpt}");
        assert!(excerpt.contains("<strong>shelves</strong>"));
        assert!(excerpt.ends_with("m …"), "{excerpt}");
        assert_eq!(
            message_excerpt("é <wood>", 3..9),
            "é <strong>&lt;wood&gt;</strong>"
        );
    }

    #[test]
    fn screen_text_excerpts_decode_one_literal_layer_before_html_escaping() {
        use solstone_core_format::content::screen_text::append_screen_text_line;

        let path = "20260101/default/100000_60/talents/screen_text.md";
        for text in [
            "2 lb roma tomatoes, 1 onion, smoked paprika: marmalade-heron-7",
            r#"![cover](https://example.test/a.png) <img src="x"> & 日本語"#,
            r#"C:\notes\draft.md &lt;tag&gt; &amp; &#33; \*literal*"#,
            "- list\n# heading\n> quote\n```\ntrailing \\",
            // Entities on the screen itself are its words, whichever the decoder knows.
            "&grave;ls&grave; &bsol; &#126;/notes",
        ] {
            let mut stored = String::new();
            append_screen_text_line(&mut stored, text);
            let display = search_display_text(path, &stored);
            assert_eq!(
                cap_words(&display),
                text.split_whitespace().collect::<Vec<_>>().join(" "),
                "{stored:?}"
            );
        }
        let mut stored = String::new();
        append_screen_text_line(&mut stored, "tomatoes, & <img> &lt;tag&gt;");
        let display = search_display_text(path, &stored);
        assert_eq!(
            excerpt_html(&display, None, "tomatoes", true).0,
            "<strong>tomatoes</strong>, &amp; &lt;img&gt; &amp;lt;tag&amp;gt;"
        );
    }

    #[test]
    fn other_search_sources_keep_their_already_decoded_text() {
        let text = r"C:\notes\draft.md &lt;tag&gt; &amp;";
        for path in [
            "20260101/import/100000_60/image.md",
            "20260101/default/100000_60/talents/other.md",
            "entity_search:example",
        ] {
            assert_eq!(search_display_text(path, text), text);
            assert_eq!(owner_entry_text(path, text, None, ENGLISH), text);
        }
        // Imported descriptions have already crossed the Markdown chunker.
        let text = "tomatoes, & <img>";
        let markdown = format!("> {}\n", solstone_core_format::markdown::literal_text(text));
        let chunks = solstone_core_format::chunker::format_markdown(&markdown);
        let chunk = &chunks.chunks[0].markdown;
        let display = search_display_text("20260101/import/100000_60/image.md", chunk);
        let excerpt = highlight(&display, "tomatoes");
        assert!(excerpt.contains("<strong>tomatoes</strong>"), "{excerpt}");
        assert!(excerpt.contains("&amp;"), "{excerpt}");
        assert!(!excerpt.contains("&amp;amp;"), "{excerpt}");
        assert!(!excerpt.contains('\\'), "{excerpt}");
        assert!(!excerpt.contains("<img"), "{excerpt}");
    }

    #[test]
    fn highlighting_matches_visible_text_without_splitting_html_entities_or_tags() {
        assert_eq!(highlight("& < >", "amp lt gt"), "&amp; &lt; &gt;");
        assert_eq!(
            highlight("<img src=x> &lt;", "\"<img\" \"&lt;\""),
            "<strong>&lt;img</strong> src=x&gt; <strong>&amp;lt;</strong>"
        );
        assert_eq!(
            highlight("stronger STRONG 日本語", "strong stronger"),
            "<strong>stronger</strong> <strong>STRONG</strong> 日本語"
        );
    }

    #[test]
    fn highlighting_marks_the_words_that_matched_and_not_parts_of_others() {
        assert_eq!(
            highlight("was it as fast as last time?", "as"),
            "was it <strong>as</strong> fast <strong>as</strong> last time?"
        );
        assert_eq!(
            highlight("reports of the report, reporting", "report"),
            "reports of the <strong>report</strong>, reporting"
        );
        // Search falls back to the start of a longer word, and then it is marked.
        assert_eq!(
            highlight("reports, not misreported", "report"),
            "reports, not misreported"
        );
        assert_eq!(
            highlight("reports, not misreported", "report*"),
            "<strong>report</strong>s, not misreported"
        );
        assert_eq!(highlight("castle", "cas"), "castle");
        // No spaces between words, so every occurrence is one.
        assert_eq!(
            highlight("日本語の本", "日本"),
            "<strong>日本</strong>語の本"
        );
    }

    #[test]
    fn experiences_keep_their_title_passage_and_local_clock() {
        let raw = format!(
            "# Glass & clay\nFacet: studio | Span: 2026-11-11T09:05:00-07:00 to 2026-11-11T10:22:00-07:00\n\n{}Facet: cobalt glaze",
            "earthenware ".repeat(80)
        );
        let (excerpt, times) = experience_excerpt(&raw, "cobalt").unwrap();
        assert_eq!(times.unwrap(), ["090500", "102200"]);
        assert!(excerpt.starts_with("Glass &amp; clay "), "{excerpt}");
        assert!(
            excerpt.contains("Facet: <strong>cobalt</strong> glaze"),
            "{excerpt}"
        );
        assert!(!excerpt.contains("studio") && !excerpt.contains("Span:"));
        let start = experience_excerpt("# Kiln\nSpan: 2026-11-11T17:02:00", "kiln").unwrap();
        assert_eq!(start.1.unwrap(), ["170200", ""]);
        assert!(experience_excerpt("# Title\n\nFacet: a line in the story", "line").is_none());
    }

    #[test]
    fn a_match_in_a_timed_moment_keeps_its_words_and_the_owners_dates() {
        use solstone_core_format::content::{Family, produce_chunks};
        let chunks = produce_chunks(
            Family::Experience,
            "facets/work/experiences/20260304.jsonl",
            r#"{"title":"Studio","summary":"Visit on 2026-03-04","moments":[{"started_at":"2026-03-04 18:00","ended_at":"2026-03-04 19:30","summary":"Cobalt glaze due 2026-03-11."}]}"#,
        );
        let raw = &chunks.chunks[0].content;
        assert!(raw.contains("18:00 to 2026-03-04 19:30"));
        let (excerpt, _) = experience_excerpt(raw, "cobalt").unwrap();
        assert!(excerpt.contains("Visit on 2026-03-04"), "{excerpt}");
        assert!(
            excerpt.contains("<strong>Cobalt</strong> glaze due 2026-03-11."),
            "{excerpt}"
        );
        assert!(
            !excerpt.contains("18:00") && !excerpt.contains("19:30"),
            "{excerpt}"
        );
    }

    #[test]
    fn an_excerpt_drops_markdown_markers_that_open_a_line() {
        assert_eq!(
            cap_words("## Topics\n\n- field versioning ownership\n> quoted\n* starred"),
            "Topics field versioning ownership quoted starred"
        );
    }

    #[test]
    fn an_excerpt_keeps_the_same_characters_inside_a_line() {
        assert_eq!(
            cap_words("Checked #balcony-beta - all green\n#hashtag first\n2 * 3"),
            "Checked #balcony-beta - all green #hashtag first 2 * 3"
        );
    }

    #[test]
    fn a_long_entry_shows_the_words_around_a_match_past_its_opening() {
        let words =
            |from: usize, to: usize| (from..to).map(|n| format!("w{n}")).collect::<Vec<_>>();
        let mut long = words(0, 200);
        long[120] = "kiln".to_owned();
        let shown = highlight(&long.join(" "), "kiln");
        assert!(shown.contains("<strong>kiln</strong>"), "{shown}");
        assert!(
            shown.starts_with('\u{2026}') && shown.ends_with('\u{2026}'),
            "{shown}"
        );
        assert_eq!(shown.matches('w').count(), EXCERPT_WORDS - 1, "{shown}");

        // The last word still gets a full excerpt, with nothing cut after it.
        long[199] = "glaze".to_owned();
        let last = highlight(&long.join(" "), "glaze");
        assert!(last.ends_with("<strong>glaze</strong>"), "{last}");
        assert_eq!(last.split_whitespace().count(), EXCERPT_WORDS + 1, "{last}");

        // A match in the opening, or none at all, keeps the opening.
        long[3] = "kiln".to_owned();
        assert!(highlight(&long.join(" "), "kiln").starts_with("w0 "));
        assert!(highlight(&long.join(" "), "absent").starts_with("w0 "));
        // Only the owner's page moves to the match.
        let shown = |owner_view| excerpt_html(&long.join(" "), None, "glaze", owner_view).0;
        assert!(shown(true).contains("<strong>glaze</strong>"));
        assert!(shown(false).starts_with("w0 ") && shown(false).ends_with("..."));
    }

    #[test]
    fn a_match_that_crosses_the_end_of_the_opening_is_shown_whole() {
        let mut long = (0..80).map(|n| format!("w{n}")).collect::<Vec<_>>();
        long[49] = "wood".to_owned();
        long[50] = "kiln".to_owned();
        assert!(highlight(&long.join(" "), "\"wood kiln\"").contains("<strong>wood kiln</strong>"));
    }

    #[test]
    fn a_spoken_line_gives_its_time_to_the_card_and_keeps_its_words() {
        let path = "chronicle/20260101/default/100000_300/audio.jsonl";
        let line = "[10:02:09] Mira: the kiln";
        assert_eq!(moment_time(path, line).as_deref(), Some("10:02:09"));
        assert_eq!(
            owner_entry_text(path, line, None, ENGLISH),
            "Mira: the kiln"
        );
        for other in ["[laughs] the kiln", "[10:02:09]", "the kiln"] {
            assert_eq!(moment_time(path, other).as_deref(), Some("10:00:00"));
            assert_eq!(owner_entry_text(path, other, None, ENGLISH), other);
        }
    }

    #[test]
    fn an_entry_takes_its_moments_start_and_only_when_it_has_one() {
        for path in [
            "20260101/default/100000_300/talents/activity.md",
            "chronicle/20260101/100000_300/talents/activity.md",
        ] {
            assert_eq!(moment_time(path, "").as_deref(), Some("10:00:00"), "{path}");
        }
        for path in [
            "20260101/talents/pulse.jsonl",
            "20260101/import.lunchmoney/120000_300/transaction_rows.jsonl",
            "20260101/agent-memory-ab12/100000_0/memory.md",
            "entity_search:kiln",
        ] {
            assert_eq!(moment_time(path, ""), None, "{path}");
        }
    }

    #[test]
    fn a_summary_says_each_thing_once_and_without_its_labels() {
        let path = "20260101/default/100000_300/talents/sense.json";
        let shown = |text: &'static str, query| owner_excerpt(path, Cow::Borrowed(text), query);
        let repeated = "Fired the kiln.\n\n- Mira \u{2014} Loaded it.\n\n### Facets\n- studio: Fired the kiln. (high)\n- home: Cooked. (low)\n\n**Speakers:** Mira";
        assert_eq!(
            shown(repeated, "kiln"),
            "Fired the kiln.\n\n- Mira \u{2014} Loaded it.\n\n- home: Cooked.\n\n**Speakers:** Mira"
        );
        // Only the facet's name matched, so its line stays to show why.
        assert!(shown(repeated, "studio").contains("- studio: Fired the kiln."));
        let topics = "20260101/default/100000_300/talents/topics.md";
        assert_eq!(
            owner_excerpt(topics, Cow::Borrowed("## Topics\n\n- glazes"), "glazes"),
            "- glazes"
        );
    }

    #[test]
    fn outputs_of_one_moment_that_say_the_same_are_one() {
        let said = |path: &str, text: &str| said_in_moment(path, text);
        let summary = "20260101/default/100000_300/talents/sense.json";
        let activity = "20260101/default/100000_300/talents/activity.md";
        assert_eq!(
            said(summary, "Fired the kiln."),
            said(activity, "- Fired the  kiln")
        );
        assert_ne!(
            said(activity, "Fired the kiln."),
            said(
                "20260101/default/101000_300/talents/activity.md",
                "Fired the kiln."
            )
        );
        // Two people can say the same word in one moment.
        assert_eq!(
            said("20260101/default/100000_300/audio.jsonl", "Yes."),
            None
        );
    }

    #[test]
    fn marks_follow_what_was_searched_and_not_how_it_was_asked() {
        // The operators aren't words, and a word asked to be left out never shows.
        assert_eq!(
            highlight("release notes and a burnt burn", "release AND burn*"),
            "<strong>release</strong> notes and a <strong>burn</strong>t <strong>burn</strong>"
        );
        assert_eq!(
            highlight("release the burn", "release NOT burn"),
            "<strong>release</strong> the burn"
        );
        assert_eq!(
            highlight(
                "a release burn in the garden, then a burn",
                "\"release burn\" garden"
            ),
            "a <strong>release burn</strong> in the <strong>garden</strong>, then a burn"
        );
        assert_eq!(highlight("Dinner.", "dinner?"), "<strong>Dinner</strong>.");
    }

    #[test]
    fn marks_fold_letters_as_the_index_does_and_never_split_one() {
        for (text, query, marked) in [
            ("Übung", "übung", "<strong>Übung</strong>"),
            ("über uns", "uber", "<strong>über</strong> uns"),
            (
                "cafe\u{301} noir",
                "cafe",
                "<strong>cafe\u{301}</strong> noir",
            ),
            ("12 pots", "\u{967}\u{968}", "<strong>12</strong> pots"),
            ("Søren", "soren", "Søren"),
            ("İzmir 🏺 kiln", "kiln", "İzmir 🏺 <strong>kiln</strong>"),
            ("İİ izmir", "izmir", "İİ <strong>izmir</strong>"),
        ] {
            assert_eq!(highlight(text, query), marked, "{query} in {text}");
        }
        assert_eq!(
            highlight("at 21\u{1}46 by the kiln", "kiln"),
            "at 21\u{1}46 by the <strong>kiln</strong>"
        );
    }

    #[test]
    fn highlight_marks_whole_devanagari_words_that_search_matched() {
        let marked = highlight("पुण्यात पाणी आले, पुणे येथे", "पुणे");
        assert_eq!(
            marked,
            "<strong>पुण्यात</strong> पाणी आले, <strong>पुणे</strong> येथे"
        );
        assert_eq!(
            highlight("रामने राम पाहिला", "\"राम\""),
            "रामने <strong>राम</strong> पाहिला"
        );
        assert_eq!(highlight("तोंड धुतले", "तो"), "तोंड धुतले");
        assert_eq!(
            highlight("नाकाम करना, काम करना", "\"काम करना\""),
            "नाकाम करना, <strong>काम करना</strong>"
        );
    }

    #[test]
    fn highlight_marks_the_vietnamese_words_that_search_matched() {
        assert_eq!(
            highlight("Đỗ Mai, Domai, do đó", "do mai"),
            "<strong>Đỗ</strong> <strong>Mai</strong>, Domai, <strong>do</strong> <strong>đó</strong>"
        );
        assert_eq!(highlight("Hạ gặp Hà", "Hạ"), "<strong>Hạ</strong> gặp Hà");
        assert_eq!(highlight("Mò têp", "mo"), "<strong>Mò</strong> têp");
        assert_eq!(highlight("Đỗ Mai", "\"do\""), "Đỗ Mai");
        assert_eq!(
            highlight("do it, redo", "do"),
            "<strong>do</strong> it, redo"
        );
    }

    #[test]
    fn highlight_marks_whole_telugu_words_that_search_matched() {
        assert_eq!(
            highlight("పాటలో వీణ, నియమాలు పాటించాలి, పేట", "పాట"),
            "<strong>పాటలో</strong> వీణ, నియమాలు పాటించాలి, పేట"
        );
        assert_eq!(
            highlight("ఫోన్\u{200c}లో మాట్లాడాం", "ఫోను"),
            "<strong>ఫోన్\u{200c}లో</strong> మాట్లాడాం"
        );
        assert_eq!(highlight("పాటలు, పాట", "\"పాట\""), "పాటలు, <strong>పాట</strong>");
        assert_eq!(
            highlight("రేపు మాట్లాడాను", "మాట్లాడ*"),
            "రేపు <strong>మాట్లాడాను</strong>"
        );
        assert_eq!(
            highlight("Teamsలో కాల్, Zoomలో మీటింగ్", "Zoomలో"),
            "Teamsలో కాల్, <strong>Zoomలో</strong> మీటింగ్"
        );
    }

    #[test]
    fn highlight_marks_japanese_kana_and_korean_particles_without_false_prefix_matches() {
        let ja = highlight(
            "プロジェクトの進捗を確認するミーティングを設定しました。",
            "ミーティング",
        );
        assert!(ja.contains("<strong>ミーティング</strong>"), "{ja}");

        // Quoted unspaced CJK queries keep highlighting exact matches touching adjacent characters.
        let ja_quoted_kana = highlight(
            "プロジェクトの進捗を確認するミーティングを設定しました。",
            "\"ミーティング\"",
        );
        assert!(
            ja_quoted_kana.contains("<strong>ミーティング</strong>"),
            "{ja_quoted_kana}"
        );
        let ja_quoted_kanji = highlight("会議室の予約を田中さんに頼んだ。", "\"会議室\"");
        assert!(
            ja_quoted_kanji.contains("<strong>会議室</strong>"),
            "{ja_quoted_kanji}"
        );
        let zh_quoted = highlight("今天的会议讨论了预算。", "\"预算\"");
        assert!(zh_quoted.contains("<strong>预算</strong>"), "{zh_quoted}");

        let ko_stem = highlight("회의를 마쳤다", "회의");
        assert!(ko_stem.contains("<strong>회의</strong>를"), "{ko_stem}");

        let ko_punct = highlight("회의가 길어졌다", "회의에서?");
        assert!(ko_punct.contains("<strong>회의</strong>가"), "{ko_punct}");

        for hit_text in ["차를.", "(차를) 맡겼다"] {
            let highlighted = highlight(hit_text, "차");
            assert!(
                highlighted.contains("<strong>차</strong>를"),
                "{hit_text} -> {highlighted}"
            );
        }
        let ko_false_one = highlight("차이가 크지 않다", "차");
        assert!(!ko_false_one.contains("<strong>"), "{ko_false_one}");

        // Quoted 4-char Korean term stays exact and does not prefix-highlight longer forms.
        let ko_quoted = highlight("회의에서는 길어졌다", "\"회의에서\"");
        assert!(!ko_quoted.contains("<strong>"), "{ko_quoted}");

        // Explicit prefix keeps its written stem without particle stripping, and still
        // highlights short explicit prefixes (< MIN_START_CHARS) when the written stem matches.
        let ko_explicit_prefix = highlight("회의가 길어졌다", "회의에서*");
        assert!(
            !ko_explicit_prefix.contains("<strong>"),
            "{ko_explicit_prefix}"
        );
        let ko_short_explicit_prefix = highlight("회의를 마쳤다", "회의*");
        assert!(
            ko_short_explicit_prefix.contains("<strong>회의</strong>를"),
            "{ko_short_explicit_prefix}"
        );
    }

    // G2-23: this is the exact shape the review captured — a quoted phrase whose two
    // words are not adjacent in the visible excerpt. The old word-at-a-time highlighter
    // bolded the lone "burn" inside "vpe:burn", claiming a phrase match the excerpt does
    // not show. Honoring the phrase as one unit means it is not highlighted at all here,
    // which is the honest answer for this excerpt.
    #[test]
    fn highlight_does_not_bold_one_half_of_an_unmatched_phrase() {
        let text = "navigated to vpe:burn where an ai assistant completed a handoff";
        let result = highlight(text, "\"release burn\"");
        assert!(!result.contains("<strong>"));
        assert!(result.contains("vpe:burn"));
    }

    #[test]
    fn highlight_bolds_a_genuinely_adjacent_phrase_as_one_span() {
        let text = "we discussed the release burn timeline next";
        let result = highlight(text, "\"release burn\"");
        assert!(result.contains("<strong>release burn</strong>"));
        // Not split into two independent spans.
        assert!(!result.contains("<strong>release</strong>"));
        assert!(!result.contains("<strong>burn</strong>"));
    }

    // F-5: the readable path used to run on the client, on an excerpt the
    // server had already capped at 50 words — so a record with more than 50
    // words in it stopped parsing as JSON and the owner got the raw record
    // back for exactly the entries with the most to say.
    #[test]
    fn a_long_record_still_reads_as_sentences() {
        let sentence = "the release burn ran again ".repeat(40);
        let record = json!({
            "headline": "thursday afternoon",
            "summary": sentence.trim(),
            "model": "local/qwen3.5-4b",
            "ts": 1_788_662_697_014_i64,
        })
        .to_string();
        assert!(record.split_whitespace().count() > 50);
        let readable = readable_record(&record).expect("a stored record reads");
        assert!(
            readable
                .text
                .starts_with("thursday afternoon. the release burn ran again"),
            "{}",
            readable.text
        );
        assert!(!readable.text.contains("qwen3.5-4b"));
        assert_eq!(readable.ts, Some(1_788_662_697_014));
        // The readable text is what the excerpt is built from now, so the
        // matched terms are still bolded on it (L12).
        let excerpt = highlight(&readable.text, "\"release burn\"");
        assert!(
            excerpt.contains("<strong>release burn</strong>"),
            "{excerpt}"
        );
        assert!(excerpt.ends_with("..."), "{excerpt}");
    }

    #[test]
    fn a_short_record_reads_as_sentences() {
        let record = json!({"headline": "release burn", "summary": "it finished.", "ts": 1_788_662_697_014_i64})
            .to_string();
        let readable = readable_record(&record).expect("a stored record reads");
        assert_eq!(readable.text, "release burn. it finished.");
    }

    // F-22: of two values where one contains the other, the longer one carries
    // everything the shorter one said. Keeping the shorter one threw away the
    // sentence and left the fragment.
    #[test]
    fn a_containing_value_replaces_the_one_it_contains() {
        let record = json!({
            "headline": "release burn",
            "summary": "release burn finished at noon.",
        })
        .to_string();
        let readable = readable_record(&record).expect("a stored record reads");
        assert_eq!(readable.text, "release burn finished at noon.");
    }

    // Fresh-eyes 2 #4: the longer-wins replacement was only compared against
    // the one part it matched, so "noon" pushed before it survived beside the
    // sentence that already said it.
    #[test]
    fn a_replacement_also_drops_the_parts_it_contains() {
        let record = json!({
            "headline": "release burn",
            "summary": "noon",
            "text": "release burn finished at noon.",
        })
        .to_string();
        let readable = readable_record(&record).expect("a stored record reads");
        assert_eq!(readable.text, "release burn finished at noon.");
    }

    // Fresh-eyes 2 #3: a row can match on a field the readable sentences never
    // carry. Bolding nothing reads as a result with no reason to be there, so
    // the stored record is the excerpt for exactly that row.
    #[test]
    fn a_match_outside_the_readable_fields_falls_back_to_the_record() {
        let record = json!({
            "headline": "thursday afternoon",
            "summary": "it finished.",
            "model": "local/qwen3.5-4b",
        })
        .to_string();
        let readable = readable_record(&record).expect("a stored record reads");
        let (excerpt, excerpt_is_record) = excerpt_html(&record, Some(&readable), "qwen3.5", true);
        assert!(excerpt.contains("<strong>qwen3.5</strong>"), "{excerpt}");
        // Fresh-eyes 3 #3: the card must not then print the same JSON again
        // under "the stored record".
        assert!(excerpt_is_record);
        // An ordinary hit still reads as sentences, not as a stored record.
        let (ordinary, ordinary_is_record) =
            excerpt_html(&record, Some(&readable), "thursday", true);
        assert_eq!(
            ordinary,
            "<strong>thursday</strong> afternoon. it finished."
        );
        assert!(!ordinary_is_record);
        // No match anywhere leaves the sentences, never the braces.
        let (neither, neither_is_record) = excerpt_html(&record, Some(&readable), "garden", true);
        assert_eq!(neither, "thursday afternoon. it finished.");
        assert!(!neither_is_record);
    }

    // Fresh-eyes 2 #13: the old client read `ts` with `Number(record.ts)`, so
    // an imported record that stored it as a string or a float still showed a
    // time. Reading only `as_i64` dropped it off exactly those rows.
    #[test]
    fn a_string_or_float_timestamp_is_still_read() {
        let string_ts = json!({"headline": "release burn", "ts": "1788662697014"}).to_string();
        assert_eq!(
            readable_record(&string_ts).expect("reads").ts,
            Some(1_788_662_697_014)
        );
        let float_ts =
            json!({"headline": "release burn", "ts": 1_788_662_697_014.0_f64}).to_string();
        assert_eq!(
            readable_record(&float_ts).expect("reads").ts,
            Some(1_788_662_697_014)
        );
        let seconds_string = json!({"headline": "release burn", "ts": " 1788662697 "}).to_string();
        assert_eq!(
            readable_record(&seconds_string).expect("reads").ts,
            Some(1_788_662_697_000)
        );
        let nonsense = json!({"headline": "release burn", "ts": "not a time"}).to_string();
        assert_eq!(readable_record(&nonsense).expect("reads").ts, None);
    }

    // F-32: an imported record can carry seconds. No millisecond journal
    // timestamp is below 1e11, so a value under it is read as seconds.
    #[test]
    fn a_seconds_timestamp_is_read_as_seconds() {
        assert_eq!(record_millis(1_788_662_697), Some(1_788_662_697_000));
        assert_eq!(record_millis(1_788_662_697_014), Some(1_788_662_697_014));
        assert_eq!(record_millis(0), None);
        assert_eq!(record_millis(-1), None);
    }

    #[test]
    fn pulse_details_are_readable_search_text() {
        let raw = json!({"title":"a quiet afternoon", "one_sentence":"A plan took shape.",
            "full_details":"You outlined the orchard planting plan.", "needs_you":[]})
        .to_string();
        let record = readable_record(&raw).expect("Pulse text");
        assert!(record.text.contains("orchard planting plan"));
        assert!(!record.text.contains("full_details"));
    }

    #[test]
    fn text_that_is_not_a_record_is_left_alone() {
        assert!(readable_record("we discussed the release burn timeline").is_none());
        assert!(readable_record("{not json}").is_none());
        assert!(readable_record(r#"{"model": "local/qwen3.5-4b"}"#).is_none());
    }

    #[test]
    fn highlight_keeps_bolding_independent_unquoted_words() {
        let text = "release notes mention a burn later on";
        let result = highlight(text, "release burn");
        assert!(result.contains("<strong>release</strong>"));
        assert!(result.contains("<strong>burn</strong>"));
    }
}

#[cfg(test)]
mod facet_reader_tests {
    #![allow(clippy::disallowed_methods)]
    use super::*;

    fn highlight(text: &str, query: &str) -> String {
        super::highlight(text, &SearchedWords::of(query))
    }

    fn excerpt_html(text: &str, query: &str) -> String {
        super::excerpt_html(text, None, &SearchedWords::of(query), true).0
    }

    #[test]
    fn a_found_entity_or_experience_is_labelled_in_the_readers_language() {
        // The index files each entity's own record under `entity`, and each
        // experience under `experience`.
        for kind in ["entity", "experience"] {
            assert_eq!(agent_label(kind), kind);
            for locale in solstone_core_journal_config::packaged_locales() {
                if *locale != ENGLISH {
                    assert_ne!(agent_label_for_locale(locale, kind), kind, "{locale}");
                }
            }
        }
    }

    #[test]
    fn facets_come_from_the_store_and_a_damaged_one_is_left_out() {
        let root = std::env::temp_dir().join(format!(
            "records-web-facets-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let write = |relative: &str, text: &str| {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write("facets/work/facet.json", r#"{"title":"Work","muted":true}"#);
        write("facets/plain/facet.json", r##"{"color":"#fff"}"##);
        write("facets/broken/facet.json", r#"["not an object"]"#);
        write(".facet-merge-scratch/facet.json", "{}");
        write(
            "facets/.facet-merge-scratch/facet.json",
            r#"{"title":"Scratch"}"#,
        );
        let found = facets(&root);
        assert_eq!(found.keys().collect::<Vec<_>>(), ["plain", "work"]);
        assert_eq!(found["work"].title, "Work");
        assert_eq!(found["plain"].title, "plain");
        assert_eq!(
            std::fs::read_to_string(root.join("facets/broken/facet.json")).unwrap(),
            r#"["not an object"]"#
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[tokio::test]
    async fn search_projects_only_the_indexed_writer_document_for_an_owner() {
        use solstone_core_format::stored_markdown::{Document, Message};
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let rel = "20260202/default/080000_60/talents/topics.md";
        let path = root.join("chronicle").join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut doc = Document::plain("## ".into());
        doc.push_message(Message::Topics);
        doc.push_str("\n- matching synthetic wording and Topics\n");
        std::fs::write(&path, doc.as_bytes()).unwrap();
        doc.save_display_receipt(&path).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        async fn json(response: Response) -> Value {
            assert_eq!(response.status(), StatusCode::OK);
            serde_json::from_slice(
                &axum::body::to_bytes(response.into_body(), 1 << 20)
                    .await
                    .unwrap(),
            )
            .unwrap()
        }
        let search = |owner_view| {
            search_response_in(
                root.to_owned(),
                SearchQuery {
                    q: Some("matching".into()),
                    owner_view,
                    ..Default::default()
                },
                "en-XA",
            )
        };
        let response = json(search(true)).await;
        let hit = &response["days"][0]["results"][0];
        let query = || EntryQuery {
            path: hit["path"].as_str().unwrap().into(),
            idx: hit["idx"].as_i64().unwrap(),
            entry_id: hit["entry_id"].as_i64().unwrap(),
        };
        let text = |v: &Value| v["content"].as_str().unwrap().to_owned();
        let entry = json(entry_api(root.into(), Query(query()), "en-XA").await).await;
        let raw = json(
            read_api(
                root.into(),
                Query(ReadQuery {
                    path: Some(query().path),
                    idx: Some(query().idx),
                    entry_id: Some(query().entry_id),
                    ..Default::default()
                }),
                "en-XA",
            )
            .await,
        )
        .await;
        assert_eq!(
            text(&entry),
            format!(
                "## {}\n\nmatching synthetic wording and Topics",
                Message::Topics.render("en-XA")
            )
        );
        assert_eq!(
            text(&raw),
            "## Topics\n\nmatching synthetic wording and Topics"
        );
        // The card already says these are topics, so its excerpt is what follows
        // the heading, with the writer's own "Topics" left alone.
        assert_eq!(
            hit["text"],
            highlight("matching synthetic wording and Topics", "matching")
        );
        assert_eq!(
            json(search(false)).await["days"][0]["results"][0]["text"],
            highlight(&text(&raw), "matching")
        );
        let mut reindexed = query();
        reindexed.entry_id += 100;
        let relocated = json(entry_api(root.into(), Query(reindexed), "en-XA").await).await;
        assert_eq!(relocated["reindexed_since_search"], true);
        assert_eq!(text(&relocated), text(&entry));
        // A concurrent writer can keep the English bytes and move the writer-owned field.
        // The already-returned hit must keep its first stamp and decline that new projection.
        let mut index = open_owner_index(root, OwnerBoundary).unwrap();
        let request = SearchRequest {
            query: "matching".into(),
            ..Default::default()
        };
        let plan = index.resolve_counts(&request, today(root)).unwrap().plan;
        let days = ["20260202".into()];
        let earlier = index.fetch_localized_day_hits(&plan, &days, 5).unwrap();
        assert_eq!(localized_hit_text(root, &earlier, "en-XA").len(), 1);
        let mut revised = Document::plain("## Topics\n- matching synthetic wording and ".into());
        revised.push_message(Message::Topics);
        revised.push_str("\n");
        assert_eq!(doc.as_bytes(), revised.as_bytes());
        revised.save_display_receipt(&path).unwrap();
        let stamp =
            solstone_core_format::stored_markdown::index_stamp(root, &path, &revised).unwrap();
        let db =
            rusqlite::Connection::open(solstone_core_indexer_store::db::db_path(root)).unwrap();
        db.execute(
            "UPDATE files SET display_stamp=? WHERE path=?",
            rusqlite::params![stamp, rel],
        )
        .unwrap();
        assert!(localized_hit_text(root, &earlier, "en-XA").is_empty());
        let later = index.fetch_localized_day_hits(&plan, &days, 5).unwrap();
        assert_eq!(localized_hit_text(root, &later, "en-XA").len(), 1);
        drop(index);
        let excerpt = |last: &str| {
            highlight(
                &format!("matching synthetic wording and {last}"),
                "matching",
            )
        };
        assert_eq!(
            json(search(true)).await["days"][0]["results"][0]["text"],
            excerpt(&Message::Topics.render("en-XA"))
        );
        let original = std::fs::read(&path).unwrap();
        std::fs::write(&path, "## Changed\n- another name\n").unwrap();
        let stale = json(entry_api(root.into(), Query(query()), "en-XA").await).await;
        assert_eq!(stale, raw);
        std::fs::write(&path, original).unwrap();
        std::fs::remove_file(path.with_extension("md.display")).unwrap();
        assert_eq!(
            json(entry_api(root.into(), Query(query()), "en-XA").await).await,
            raw
        );
        assert_eq!(
            json(search(true)).await["days"][0]["results"][0]["text"],
            excerpt("Topics")
        );
        // The reader can open a pre-stamp database before the writer has upgraded it.
        revised.save_display_receipt(&path).unwrap();
        db.execute("ALTER TABLE files DROP COLUMN display_stamp", [])
            .unwrap();
        assert_eq!(
            json(entry_api(root.into(), Query(query()), "en-XA").await).await,
            raw
        );
        assert_eq!(
            json(search(true)).await["days"][0]["results"][0]["text"],
            excerpt("Topics")
        );
    }

    #[tokio::test]
    async fn a_briefing_from_clipped_input_is_translated_with_its_notice() {
        use solstone_core_format::stored_markdown::Message;
        let locale = solstone_core_convey_http::window_catalog::packaged_locale(Some("fr"));
        assert_ne!(locale, ENGLISH, "every build carries French");
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let path = root.join("chronicle/20260202/talents/morning_briefing.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let briefing = |line: &str| {
            json!({"yesterday": [line], "needs_attention": [],
                "partial_input": {"dropped_entries": 3}})
            .to_string()
        };
        std::fs::write(&path, briefing("Shipped the kestrel.")).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        async fn body(response: Response) -> Value {
            assert_eq!(response.status(), StatusCode::OK);
            let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
                .await
                .unwrap();
            serde_json::from_slice(&bytes).unwrap()
        }
        let found = body(search_response_in(
            root.to_owned(),
            SearchQuery {
                q: Some("kestrel".into()),
                owner_view: true,
                ..Default::default()
            },
            locale,
        ))
        .await;
        let hit = &found["days"][0]["results"][0];
        let entry = || async {
            let query = EntryQuery {
                path: hit["path"].as_str().unwrap().into(),
                idx: hit["idx"].as_i64().unwrap(),
                entry_id: hit["entry_id"].as_i64().unwrap(),
            };
            let entry = body(entry_api(root.into(), Query(query), locale).await).await;
            entry["content"].as_str().unwrap().to_owned()
        };
        let heading = |locale| text(locale, "journal.window.briefing.section.yesterday");
        let notice = |locale| Message::PartialInput.render(locale);
        let shown = entry().await;
        assert!(shown.contains(&heading(locale)), "{shown}");
        assert!(shown.contains(&notice(locale)), "{shown}");
        assert!(shown.contains("Shipped the kestrel."), "{shown}");
        assert!(!shown.contains(&heading(ENGLISH)), "{shown}");
        assert!(
            hit["text"].as_str().unwrap().contains(&heading(locale)),
            "{hit}"
        );
        // The file no longer holds what was indexed: the indexed English stands.
        std::fs::write(&path, briefing("Shipped the heron.")).unwrap();
        let stale = entry().await;
        assert!(stale.contains(&heading(ENGLISH)), "{stale}");
        assert!(stale.contains(&notice(ENGLISH)), "{stale}");
        assert!(stale.contains("Shipped the kestrel."), "{stale}");
    }

    #[tokio::test]
    async fn read_briefing_aliases_morning_briefing_and_resolves_latest_day_without_falling_back_on_explicit_day()
     {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let today = today_day(root);
        let yesterday = solstone_core_time::day_key(
            solstone_core_time::parse_day(&today)
                .unwrap()
                .yesterday()
                .unwrap(),
        );
        let two_days_ago = solstone_core_time::day_key(
            solstone_core_time::parse_day(&yesterday)
                .unwrap()
                .yesterday()
                .unwrap(),
        );
        let future_day = "20990101";

        let write_briefing = |day: &str, body: &str| {
            let p = root.join(format!("chronicle/{day}/talents/morning_briefing.json"));
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, body).unwrap();
        };
        write_briefing(
            &yesterday,
            r#"{"metadata":{"generated":"2026-01-02T07:00:00","model":"m"},"yesterday":["Yesterday item."]}"#,
        );
        // A future-dated directory must never win over today/yesterday.
        write_briefing(
            future_day,
            r#"{"metadata":{"generated":"2099-01-02T07:00:00","model":"m"},"yesterday":["Future item."]}"#,
        );
        // Segment-level `morning_briefing.json` must NOT be returned via `briefing` alias.
        let seg_dir = root.join(format!("chronicle/{yesterday}/default/090000_300/talents"));
        std::fs::create_dir_all(&seg_dir).unwrap();
        std::fs::write(
            seg_dir.join("morning_briefing.json"),
            r#"{"yesterday":["seg"]}"#,
        )
        .unwrap();

        let call_read = |query: ReadQuery| {
            let root = root.to_path_buf();
            async move {
                let resp = read_api(root, Query(query), ENGLISH).await;
                let status = resp.status();
                let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
                    .await
                    .unwrap();
                let json: Value = serde_json::from_slice(&bytes).unwrap();
                (status, json)
            }
        };

        // 1. Omitted day picks yesterday (latest <= today), ignoring future_day.
        let (status, body) = call_read(ReadQuery {
            agent: Some("briefing".into()),
            ..Default::default()
        })
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["path"],
            format!("{yesterday}/talents/morning_briefing.json")
        );
        assert!(
            body["content"]
                .as_str()
                .unwrap()
                .contains("Yesterday item.")
        );

        // 2. Explicit day with a briefing returns that exact day.
        let (status, body) = call_read(ReadQuery {
            agent: Some("briefing".into()),
            day: Some(yesterday.clone()),
            ..Default::default()
        })
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["path"],
            format!("{yesterday}/talents/morning_briefing.json")
        );

        // 3. Explicit day with NO briefing returns 404 (never silently falls back).
        let (status, _) = call_read(ReadQuery {
            agent: Some("briefing".into()),
            day: Some(two_days_ago),
            ..Default::default()
        })
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // 4. Segment-scoped `agent=briefing` does NOT alias to `morning_briefing`.
        let (status, _) = call_read(ReadQuery {
            agent: Some("briefing".into()),
            day: Some(yesterday.clone()),
            segment: Some("090000_300".into()),
            ..Default::default()
        })
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // 5. Today beats yesterday once today has a valid daily summary.
        write_briefing(
            &today,
            r#"{"metadata":{"generated":"2026-01-03T07:00:00","model":"m"},"yesterday":["Today item."]}"#,
        );
        let (status, body) = call_read(ReadQuery {
            agent: Some("briefing".into()),
            ..Default::default()
        })
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["path"],
            format!("{today}/talents/morning_briefing.json")
        );
        assert!(body["content"].as_str().unwrap().contains("Today item."));
    }

    #[tokio::test]
    async fn a_filter_the_journal_has_none_of_is_refused_by_name() {
        let root = std::env::temp_dir().join(format!(
            "solstone-test-search-unknown-filter-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("facets/work")).unwrap();
        std::fs::write(root.join("facets/work/facet.json"), r#"{"title":"Work"}"#).unwrap();
        let talents = root.join("chronicle/20260101/default/100000_60/talents");
        std::fs::create_dir_all(&talents).unwrap();
        std::fs::write(talents.join("audio.md"), "audio test content\n").unwrap();
        solstone_core_indexer_store::scan::scan_journal(&root, true).unwrap();
        let search = |facet: Option<&str>, agent: Option<&str>| {
            search_response(
                root.clone(),
                SearchQuery {
                    q: Some("content".to_string()),
                    facet: facet.map(str::to_owned),
                    agent: agent.map(str::to_owned),
                    ..Default::default()
                },
            )
        };
        async fn detail(response: Response) -> (StatusCode, String) {
            let status = response.status();
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            (status, body.to_string())
        }

        let (status, body) = detail(search(Some("nosuch"), None)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(
            body.contains("no facet named nosuch") && body.contains("facets: work"),
            "{body}"
        );

        let (status, body) = detail(search(None, Some("meetings"))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(body.contains("no agent named meetings. agents: "), "{body}");

        // A real facet with nothing matching is an ordinary empty answer.
        let (status, body) = detail(search(Some("work"), None)).await;
        assert_eq!(status, StatusCode::OK, "{body}");

        std::fs::remove_dir_all(root).unwrap();
    }

    async fn body_to_json(response: axum::response::Response) -> Value {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        serde_json::from_slice(&bytes).expect("json body")
    }

    #[tokio::test]
    async fn transaction_search_respects_mixed_timing_and_never_follows_a_replaced_ordinal() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let rel = "20250220/lunchmoney.123/120000_300";
        let dir = root.join("chronicle").join(rel);
        std::fs::create_dir_all(&dir).unwrap();
        let rows = dir.join("transaction_rows.jsonl");
        let untimed = r#"{"id":1,"date":"2025-02-20","time":null,"payee":"Cedar","amount":"4.7500","currency":"usd"}"#;
        let timed = r#"{"id":2,"date":"2025-02-20","time":"12:02:00","payee":"Fir","amount":"8.7500","currency":"usd"}"#;
        std::fs::write(&rows, format!("{untimed}\n{timed}")).unwrap();
        std::fs::write(dir.join("transaction_timing.json"), r#"{"timing":"mixed"}"#).unwrap();
        std::fs::write(dir.join("transaction_summary.md"), "Cedar and Fir").unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let search = |bucket: &str| {
            search_response(
                root.to_path_buf(),
                SearchQuery {
                    transactions: true,
                    time_bucket: Some(bucket.into()),
                    ..Default::default()
                },
            )
        };
        let all = body_to_json(search("")).await;
        assert_eq!(all["total"], 3, "{all}");
        assert!(
            all["days"][0]["results"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["entry_id"].is_null())
        );
        let afternoon = body_to_json(search("afternoon")).await;
        assert_eq!(afternoon["total"], 1, "{afternoon}");
        assert_eq!(afternoon["days"][0]["results"][0]["idx"], 1);
        let old = || {
            entry_api(
                root.into(),
                Query(EntryQuery {
                    path: format!("{rel}/transaction_rows.jsonl"),
                    idx: 0,
                    entry_id: 1,
                }),
                ENGLISH,
            )
        };
        std::fs::write(&rows, timed).unwrap();
        std::fs::write(dir.join("transaction_timing.json"), r#"{"timing":"timed"}"#).unwrap();
        std::fs::write(dir.join("transaction_summary.md"), "Fir").unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        assert_eq!(body_to_json(search("afternoon")).await["total"], 2);
        assert!(old().await.status().is_client_error());
        std::fs::remove_file(rows).unwrap();
        assert!(old().await.status().is_client_error());
        assert_eq!(body_to_json(search("")).await["total"], 0);
    }

    #[tokio::test]
    async fn repeated_screen_text_keeps_each_occurrences_own_offset() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        for (key, offset) in [
            ("090000", "00:00"),
            ("100000", "02:05"),
            ("110000", "03:10"),
        ] {
            let dir = root.join(format!("chronicle/20260202/desk/{key}_300/talents"));
            std::fs::create_dir_all(&dir).unwrap();
            let mut record = format!("## {offset} · editor\n");
            solstone_core_format::content::screen_text::append_screen_text_line(
                &mut record,
                "Fired the kiln.",
            );
            std::fs::write(dir.join("screen_text.md"), record).unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let query = SearchQuery {
            owner_view: true,
            q: Some("kiln".into()),
            ..Default::default()
        };
        let shown = body_to_json(search_response(root.to_path_buf(), query.clone())).await;
        let results = shown["days"][0]["results"].as_array().unwrap();
        assert_eq!(results.len(), 1, "{shown}");
        let hit = &results[0];
        let also = hit["also"].as_array().unwrap();
        assert_eq!(also.len(), 2, "{shown}");
        for at in std::iter::once(hit).chain(also) {
            let time = at["time"].as_str().unwrap();
            assert_eq!(at["minute"], &time[3..]);
            assert!(
                at["path"]
                    .as_str()
                    .unwrap()
                    .contains(&format!("/{}0000_", &time[..2]))
            );
        }

        // One of the other recordings changed after it was indexed.
        let stale = also[0]["path"].as_str().unwrap();
        let file = root
            .join("chronicle")
            .join(stale.trim_start_matches("chronicle/"));
        assert!(file.is_file());
        std::fs::write(file, "## 00:20 · editor\n- Different text.\n").unwrap();
        let refreshed = body_to_json(search_response(root.to_path_buf(), query)).await;
        let current = &refreshed["days"][0]["results"][0];
        assert_eq!(current["path"], hit["path"]);
        assert_eq!(current["also"], json!([also[1]]));
    }

    #[tokio::test]
    async fn words_said_again_on_a_day_are_one_result_with_their_other_times() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let write = |key: &str, words: &str| {
            let talents = root.join(format!("chronicle/20260202/desk/{key}_300/talents"));
            std::fs::create_dir_all(&talents).unwrap();
            std::fs::write(talents.join("activity.md"), words).unwrap();
        };
        for n in 0..14 {
            write(&format!("09{:02}00", n * 4), "Fired the kiln.");
        }
        let long = format!("Kiln log. {}", "Shelf by shelf. ".repeat(30));
        for (key, words) in [
            ("150000", "Kiln repaired by Mira."),
            ("151000", "Kiln glaze ordered."),
            ("152000", "Kiln cooled overnight."),
            ("153000", long.as_str()),
        ] {
            write(key, words);
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let search = |owner_view| {
            search_response(
                root.to_path_buf(),
                SearchQuery {
                    q: Some("kiln".into()),
                    owner_view,
                    ..Default::default()
                },
            )
        };
        let shown = body_to_json(search(true)).await;
        let results = shown["days"][0]["results"].as_array().unwrap();
        assert_eq!((&shown["total"], results.len()), (&json!(5), 5), "{shown}");
        let texts: std::collections::BTreeSet<_> = results
            .iter()
            .map(|hit| hit["text"].as_str().unwrap())
            .collect();
        assert_eq!(texts.len(), 5, "{texts:?}");

        let fired: Vec<_> = results
            .iter()
            .filter(|hit| !hit["also"].is_null())
            .collect();
        let [fired] = fired[..] else {
            panic!("{shown}")
        };
        let also = fired["also"].as_array().unwrap();
        let mut times: Vec<_> = also.iter().map(|at| at["time"].as_str().unwrap()).collect();
        assert!(times.is_sorted(), "{times:?}");
        times.push(fired["time"].as_str().unwrap());
        times.sort_unstable();
        let all: Vec<_> = (0..14).map(|n| format!("09:{:02}:00", n * 4)).collect();
        assert_eq!(times, all);
        for at in also {
            let key = at["time"].as_str().unwrap().replace(':', "");
            let path = at["path"].as_str().unwrap();
            assert!(path.contains(&format!("/{key}_300/")), "{at}");
        }

        // Only the entry with more to read than its card shows says so.
        let more: Vec<_> = results
            .iter()
            .filter(|hit| hit["whole"].is_null())
            .collect();
        assert_eq!(more.len(), 1, "{shown}");
        assert!(more[0]["text"].as_str().unwrap().contains("Shelf by shelf"));

        let plain = body_to_json(search(false)).await;
        assert_eq!(plain["total"], 18, "{plain}");
        assert!(plain["days"][0]["results"][0]["also"].is_null());
    }

    #[tokio::test]
    async fn a_line_said_all_day_after_better_matches_leaves_the_count_and_its_times_whole() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let write = |key: &str, words: &str| {
            let talents = root.join(format!("chronicle/20260202/desk/{key}_300/talents"));
            std::fs::create_dir_all(&talents).unwrap();
            std::fs::write(talents.join("activity.md"), words).unwrap();
        };
        for (key, words) in [
            ("080000", "Kiln repaired."),
            ("081000", "Kiln glaze."),
            ("082000", "Kiln cooled."),
            ("083000", "Kiln shelves."),
            ("083500", "Kiln closed."),
            ("083600", "Kiln swept."),
            ("083700", "Kiln checked."),
            ("083800", "Kiln painted."),
            ("083900", "Kiln emptied."),
            (
                "084000",
                "The kiln door was left open while everybody went out for a long lunch by the river, and it cooled unevenly.",
            ),
        ] {
            write(key, words);
        }
        for n in 0..90 {
            let key = format!("{:02}{:02}00", 9 + n / 12, n % 12 * 5);
            write(&key, "The kiln fired again while the shelves cooled.");
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let search = |limit| {
            search_response(
                root.to_path_buf(),
                SearchQuery {
                    q: Some("kiln".into()),
                    owner_view: true,
                    limit: Some(limit),
                    ..Default::default()
                },
            )
        };
        for limit in [2, 5, 10, 100] {
            let shown = body_to_json(search(limit)).await;
            let day = &shown["days"][0];
            assert_eq!(
                (&shown["total"], &day["total"]),
                (&json!(11), &json!(11)),
                "{limit}"
            );
            let results = day["results"].as_array().unwrap();
            assert_eq!(results.len(), limit.min(11), "{limit}");
            if limit >= 10 {
                let again = results
                    .iter()
                    .find_map(|hit| hit["also"].as_array())
                    .unwrap();
                assert_eq!(again.len(), 89, "{limit}");
            }
        }
    }

    #[tokio::test]
    async fn a_summary_that_reads_like_its_activity_counts_once_for_any_limit() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        for n in 0..12 {
            // An imported moment has no time of its own to show.
            let stream = if n % 2 == 0 { "desk" } else { "import.claude" };
            let talents = root.join(format!(
                "chronicle/20260202/{stream}/09{:02}00_300/talents",
                n * 5
            ));
            std::fs::create_dir_all(&talents).unwrap();
            let words = format!("Loaded kiln shelf {n} before the glaze dried.");
            std::fs::write(talents.join("activity.md"), &words).unwrap();
            let record = json!({"content_type": "meeting", "activity_summary": words});
            std::fs::write(talents.join("sense.json"), record.to_string()).unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        for (owner_view, limit, total) in [(false, 5, 24), (true, 5, 12), (true, 100, 12)] {
            let shown = body_to_json(search_response(
                root.to_path_buf(),
                SearchQuery {
                    q: Some("kiln".into()),
                    owner_view,
                    limit: Some(limit),
                    ..Default::default()
                },
            ))
            .await;
            assert_eq!(shown["total"], total, "{limit}: {shown}");
            let results = shown["days"][0]["results"].as_array().unwrap();
            assert_eq!(results.len(), limit.min(total), "{limit}");
        }
    }

    #[tokio::test]
    async fn an_activity_reads_as_what_it_says_and_opens_at_itself() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let file = root.join("facets/home-life/activities/20260202.jsonl");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let rows = |level: f64, hidden: bool| {
            let line = "Met with Ada Example about the kiln shelves.";
            [
                json!({"id": "other", "title": "Swept the porch", "hidden": true}),
                json!({
                    "id": "meeting/1", "activity": "meeting", "facet": "home-life",
                    "title": line, "description": line, "level_avg": level, "hidden": hidden,
                    "segments": ["091500_300", "092000_300"],
                    "participation": [{"name": "Tom Sample", "role": "mentioned"}],
                    "story": {
                        "body": format!("You m{} The cedar one sags.", &line[1..]),
                        "topics": ["pottery"],
                    },
                }),
            ]
            .map(|row| row.to_string())
            .join("\n")
        };
        std::fs::write(&file, rows(0.5, false)).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let search = |q: &str, owner_view, locale| {
            search_response_in(
                root.to_path_buf(),
                SearchQuery {
                    q: Some(q.into()),
                    owner_view,
                    ..Default::default()
                },
                locale,
            )
        };
        for locale in [ENGLISH, "fr", "ja"] {
            let found = body_to_json(search("cedar", true, locale)).await;
            let hit = &found["days"][0]["results"][0];
            assert_eq!(
                hit["text"],
                "You met with Ada Example about the kiln shelves. The <strong>cedar</strong> one sags.",
                "{locale}"
            );
            assert_eq!(
                (&hit["time"], &hit["activity_id"], &hit["whole"]),
                (&json!("09:15:00"), &json!("meeting/1"), &json!(true)),
                "{locale}"
            );
            let entry = entry_response(
                root.to_path_buf(),
                EntryQuery {
                    path: hit["path"].as_str().unwrap().to_owned(),
                    idx: hit["idx"].as_i64().unwrap(),
                    entry_id: hit["entry_id"].as_i64().unwrap(),
                },
                locale,
                true,
            )
            .await;
            assert_eq!(
                body_to_json(entry).await["content"],
                "You met with Ada Example about the kiln shelves. The cedar one sags."
            );
            // What matched only beside the story still says why it is here.
            for (word, shown) in [
                ("pottery", "<strong>pottery</strong>"),
                ("\"Tom Sample\"", "<strong>Tom Sample</strong>"),
            ] {
                let found = body_to_json(search(word, true, locale)).await;
                let text = found["days"][0]["results"][0]["text"].as_str().unwrap();
                assert!(text.starts_with("You met with Ada"), "{locale}: {text}");
                assert!(text.contains(shown), "{locale}: {text}");
            }
        }
        let agent = body_to_json(search("cedar", false, ENGLISH)).await;
        let hit = &agent["days"][0]["results"][0];
        assert!(hit["text"].as_str().unwrap().contains("Facet: home-life"));
        assert!(hit["activity_id"].is_null() && hit["time"].is_null());

        // Written again since it was indexed, it is still the only one that
        // says this. Hidden since, it isn't offered.
        for (rows, id) in [
            (rows(0.75, false), json!("meeting/1")),
            (rows(0.5, true), json!(null)),
        ] {
            std::fs::write(&file, rows).unwrap();
            let found = body_to_json(search("cedar", true, ENGLISH)).await;
            let hit = &found["days"][0]["results"][0];
            assert_eq!(hit["activity_id"], id);
            assert!(!hit["text"].as_str().unwrap().contains("Facet"), "{hit}");
        }
    }

    #[tokio::test]
    async fn a_numbered_speaker_reads_as_in_the_activity_unless_the_owner_changed_it() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let file = root.join("facets/home-life/activities/20260202.jsonl");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let said =
            |aside: &str, id: &str| format!("Speaker 1{aside} said: \"Cedar for shelf {id}.\"");
        let aside = ", whom the journal has not identified,";
        let held = ["title", "description", "details", "story"];
        let rows = |title: &str| {
            std::iter::once(None)
                .chain(held.map(Some))
                .enumerate()
                .map(|(n, field)| {
                    let id = format!("a{n}");
                    let edits = field.map(|f| json!({"actor": "owner:update", "fields": [f]}));
                    json!({"id": id, "activity": "meeting", "title": format!("{title} {id}"),
                           "segments": [format!("1{n}1500_300")],
                           "story": {"body": said(aside, &id)},
                           "edits": edits.into_iter().collect::<Vec<_>>()})
                    .to_string()
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        std::fs::write(&file, rows("Shelf")).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        // Indexed before its title was written again, an entry isn't known to be
        // the activity that now has its place.
        for (now, certain) in [("Shelf", true), ("Bench", false)] {
            std::fs::write(&file, rows(now)).unwrap();
            for locale in [ENGLISH, "fr"] {
                let found = body_to_json(search_response_in(
                    root.to_path_buf(),
                    SearchQuery {
                        q: Some("cedar".into()),
                        owner_view: true,
                        ..Default::default()
                    },
                    locale,
                ))
                .await;
                let hits = found["days"][0]["results"].as_array().unwrap();
                assert_eq!(hits.len(), 1 + held.len(), "{found}");
                for hit in hits {
                    let text = hit["text"].as_str().unwrap();
                    let text = text
                        .replace("<strong>", "")
                        .replace("</strong>", "")
                        .replace("&quot;", "\"");
                    let id = (0..=held.len())
                        .map(|n| format!("a{n}"))
                        .find(|id| text.contains(&format!("shelf {id}.")))
                        .unwrap();
                    assert_eq!(hit["activity_id"].as_str(), certain.then_some(&*id));
                    let aside = if certain && id == "a0" { "" } else { aside };
                    assert!(text.contains(&said(aside, &id)), "{locale}: {text}");
                    let entry = entry_response(
                        root.to_path_buf(),
                        EntryQuery {
                            path: hit["path"].as_str().unwrap().to_owned(),
                            idx: hit["idx"].as_i64().unwrap(),
                            entry_id: hit["entry_id"].as_i64().unwrap(),
                        },
                        locale,
                        true,
                    )
                    .await;
                    let entry = body_to_json(entry).await;
                    let content = entry["content"].as_str().unwrap();
                    assert!(content.ends_with(&said(aside, &id)), "{locale}: {content}");
                }
            }
        }
    }

    #[tokio::test]
    async fn a_moment_is_one_result_and_what_arrived_in_it_is_its_own() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let write = |segment: &str, name: &str, words: &str| {
            let path = root.join("chronicle/20260202").join(segment).join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, words).unwrap();
        };
        let lines = |lines: [&str; 3]| {
            let mut rows = vec!["{\"model\":\"test\"}".to_owned()];
            for (at, line) in lines.iter().enumerate() {
                rows.push(json!({"start": format!("09:0{at}:00"), "text": line}).to_string());
            }
            rows.join("\n")
        };
        let summary =
            |words: &str| json!({"content_type": "meeting", "activity_summary": words}).to_string();
        // One stretch of time, kept many ways.
        write(
            "desk/090000_300",
            "talents/activity.md",
            "Kiln, kiln, kiln.",
        );
        write(
            "desk/090000_300",
            "talents/topics.md",
            "# Topics\n\n- kiln repair\n",
        );
        write(
            "desk/090000_300",
            "talents/sense.json",
            &summary("Looked over the kiln with a neighbor who had one like it years ago."),
        );
        write(
            "desk/090000_300",
            "audio.jsonl",
            &lines([
                "the kiln is cold",
                "is the kiln broken",
                "a new kiln costs more",
            ]),
        );
        // An hour's recording is about many things.
        write(
            "desk/120000_3600",
            "audio.jsonl",
            &lines([
                "paint for the kiln shed",
                "lunch by the kiln",
                "a kiln for the school",
            ]),
        );
        // Messages and what was written about them.
        write(
            "import.chatgpt/150000_300",
            "conversation_transcript.jsonl",
            &lines([
                "how hot is a kiln",
                "how long to fire a kiln",
                "where to buy a kiln",
            ]),
        );
        write(
            "import.chatgpt/150000_300",
            "talents/sense.json",
            &summary("Asked three things about a kiln."),
        );
        write(
            "import.chatgpt/150000_300",
            "talents/activity.md",
            "Read about how a kiln is bought and fired.",
        );
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let search = |owner_view, limit| {
            body_to_json(search_response(
                root.to_path_buf(),
                SearchQuery {
                    q: Some("kiln".into()),
                    owner_view,
                    limit: Some(limit),
                    ..Default::default()
                },
            ))
        };
        let agent = search(false, 100).await;
        let all = agent["total"].as_u64().unwrap();
        assert_eq!(all, 14, "{agent}");
        let found = search(true, 100).await;
        let hits = found["days"][0]["results"].as_array().unwrap();
        let in_moment = |key: &str| {
            hits.iter()
                .filter(|hit| hit["path"].as_str().unwrap().contains(key))
                .collect::<Vec<_>>()
        };
        let [card] = in_moment("/090000_300/")[..] else {
            panic!("{found}")
        };
        let label = |id| text(ENGLISH, id);
        let kinds = card["also_matched"]
            .as_str()
            .unwrap()
            .split(", ")
            .collect::<Vec<_>>();
        let mut sorted = kinds.clone();
        sorted.sort_unstable();
        let mut expected = [
            "journal.window.search.agent.audio",
            "journal.window.search.agent.pulse",
            "journal.window.search.agent.topics",
        ]
        .map(label);
        expected.sort_unstable();
        assert_eq!(sorted, expected, "{card}");
        for hit in in_moment("/120000_3600/") {
            assert!(hit["also_matched"].is_null(), "{hit}");
        }
        assert_eq!(in_moment("/120000_3600/").len(), 3, "{found}");
        // The three messages, and one for what was written about them.
        assert_eq!(in_moment("/150000_300/").len(), 4, "{found}");

        // The page's own numbers agree, however many it shows.
        for limit in [1, 3, 5, 100] {
            let found = search(true, limit).await;
            let day = &found["days"][0];
            let shown = day["results"].as_array().unwrap().len();
            assert_eq!(
                (&found["total"], &day["total"], &day["showing"]),
                (&json!(8), &json!(8), &json!(shown)),
                "{limit}"
            );
            assert_eq!(shown, limit.min(8), "{limit}");
        }
    }

    #[test]
    fn a_location_heading_can_explain_part_of_a_match() {
        let text = "# location on Monday, February 2, 2026\n\na visit at Cafe";
        for query in ["location", "location cafe", "Monday cafe"] {
            assert_eq!(
                location_excerpt(text, Cow::Borrowed(text), &SearchedWords::of(query)),
                text
            );
        }
    }

    #[tokio::test]
    async fn a_place_has_its_times_marked_and_a_match_takes_a_whole_time() {
        let path = "20260202/location.md";
        let line = "- a visit your phone reported at Cafe 21:15: arrived 21:46, left 22:10.";
        assert_eq!(
            owner_entry_text(path, line, None, ENGLISH),
            "- a visit your phone reported at Cafe 21:15: arrived 21\u{1}46, left 22\u{1}10."
        );
        assert_eq!(search_display_text(path, line), line);
        let shown = |query| {
            let text = owner_entry_text(path, line, None, ENGLISH);
            excerpt_html(&text, query)
        };
        assert!(shown("46").ends_with("arrived <strong>21\u{1}46</strong>, left 22\u{1}10."));
        assert!(shown("\"arrived 21:46\"").contains("<strong>arrived 21\u{1}46</strong>, left"));
        assert!(shown("cafe").contains("<strong>Cafe</strong> 21:15: arrived 21\u{1}46"));

        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        std::fs::create_dir_all(root.join("chronicle/20260202")).unwrap();
        std::fs::write(
            root.join("chronicle").join(path),
            format!("# location on Monday, February 2, 2026\n\n{line}\n"),
        )
        .unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        for (owner_view, time) in [(true, "arrived 21\u{1}46"), (false, "arrived 21:46")] {
            let found = body_to_json(search_response(
                root.to_path_buf(),
                SearchQuery {
                    q: Some("cafe".into()),
                    owner_view,
                    ..Default::default()
                },
            ))
            .await;
            let hit = &found["days"][0]["results"][0];
            assert!(hit["text"].as_str().unwrap().contains(time), "{hit}");
            if owner_view {
                assert_eq!(
                    hit["location_key"],
                    solstone_core_format::stored_markdown::location_day::search_key(
                        "20260202",
                        line.strip_prefix("- ").unwrap()
                    )
                );
                assert!(!hit["text"].as_str().unwrap().contains("2026"));
                assert_ne!(hit["whole"], true);
            } else {
                assert!(hit.get("location_key").is_none());
                assert!(hit["text"].as_str().unwrap().contains("2026"));
            }
            let entry = entry_response(
                root.to_path_buf(),
                EntryQuery {
                    path: hit["path"].as_str().unwrap().to_owned(),
                    idx: hit["idx"].as_i64().unwrap(),
                    entry_id: hit["entry_id"].as_i64().unwrap(),
                },
                ENGLISH,
                owner_view,
            )
            .await;
            let entry = body_to_json(entry).await;
            assert!(entry["content"].as_str().unwrap().contains(time), "{entry}");
        }
    }

    #[test]
    fn a_stored_control_character_is_not_taken_for_a_time() {
        let mut wrong = Vec::new();
        for (text, query, shown) in [
            // The end of the text falls inside where a time would be.
            ("hello \u{1}", "hello", "<strong>hello</strong> \u{1}"),
            // Where a time would start is inside a letter.
            ("aéx\u{1}hi", "hi", "aéx\u{1}<strong>hi</strong>"),
            ("hi\u{1}日本", "hi", "<strong>hi</strong>\u{1}日本"),
            ("\u{1}", "hello", "\u{1}"),
            (
                "price\u{1}total",
                "total",
                "price\u{1}<strong>total</strong>",
            ),
            // A marked time is still taken whole.
            ("left 21\u{1}46.", "46", "left <strong>21\u{1}46</strong>."),
        ] {
            match std::panic::catch_unwind(|| marked(text, &SearchedWords::of(query))) {
                Ok(got) if got == shown => {}
                Ok(got) => wrong.push(format!("{text:?} for {query:?} gave {got:?}")),
                Err(_) => wrong.push(format!("{text:?} for {query:?} panicked")),
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[tokio::test]
    async fn an_entry_holding_a_control_character_leaves_the_rest_of_the_results() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        for (key, words) in [
            ("080000_60", "the kiln was cold"),
            ("090000_60", "\u{1}kiln shelves"),
            ("100000_60", "the glaze kiln \u{1}"),
            ("110000_60", "a small kiln\u{1}日本"),
        ] {
            let talents = root
                .join("chronicle")
                .join("20260202")
                .join("default")
                .join(key)
                .join("talents");
            std::fs::create_dir_all(&talents).unwrap();
            std::fs::write(
                talents.join("topics.md"),
                format!("## Topics\n\n- {words}\n"),
            )
            .unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        for owner_view in [true, false] {
            let response = search_api(
                root.to_path_buf(),
                Query(SearchQuery {
                    q: Some("kiln".into()),
                    owner_view,
                    ..Default::default()
                }),
                ENGLISH,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK, "owner view {owner_view}");
            let found = body_to_json(response).await;
            assert_eq!(found["total"], 4, "{found}");
        }
    }

    #[test]
    fn an_escaped_screen_entry_reads_as_words_and_stays_html_safe() {
        let path = "20260202/desk/090000_300/talents/screen.md";
        let stored = r#"\"Two <b>pies</b> for one\"\n\u2022 \"Ask about the cedar table\"\n\u2022 \"Closed on Monday\""#;
        let shown = owner_entry_text(path, stored, None, ENGLISH);
        assert_eq!(
            excerpt_html(&shown, "cedar"),
            "&quot;Two &lt;b&gt;pies&lt;/b&gt; for one&quot; \u{2022} &quot;Ask about the <strong>cedar</strong> table&quot; \u{2022} &quot;Closed on Monday&quot;"
        );
        assert_eq!(search_display_text(path, stored), stored);
        // Text read off the screen is kept as it was there.
        let read = "20260202/desk/090000_300/talents/screen_text.md";
        let line = solstone_core_format::markdown::literal_text(stored);
        assert_eq!(owner_entry_text(read, &line, None, ENGLISH), stored);
    }

    #[test]
    fn transaction_counts_start_with_the_owners_days_when_no_words_are_given() {
        let day = Some("20250220");
        for (from, to) in [(day, day), (None, day), (day, None), (None, None)] {
            for (words, transactions, owner_view, bounded) in [
                ("  ", true, true, true),
                ("cedar", true, true, false),
                ("", false, true, false),
                ("", true, false, false),
            ] {
                let query = SearchQuery {
                    q: Some(words.into()),
                    transactions,
                    owner_view,
                    ..Default::default()
                };
                let request = search_request(query, from, to);
                assert_eq!(
                    (request.day_from.as_deref(), request.day_to.as_deref()),
                    if bounded { (from, to) } else { (None, None) }
                );
            }
        }
    }

    #[tokio::test]
    async fn transactions_filter_applies_before_counts_and_day_limit() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let day = root.join("chronicle/20250220");
        for n in 0..6 {
            let dir = day.join(format!("phone/100{n}00_60"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("note_transcript.md"), "Cedar").unwrap();
        }
        let dir = day.join("lunchmoney.123/120000_300");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("transaction_rows.jsonl"),r#"{"date":"2025-02-20","time":null,"payee":"Cedar Cafe","amount":"4.7500","currency":"usd"}"#).unwrap();
        std::fs::write(dir.join("transaction_summary.md"), "Lunch at Cedar Cafe").unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let search = |q: &str, transactions: bool| {
            search_response(
                root.to_path_buf(),
                SearchQuery {
                    q: Some(q.into()),
                    transactions,
                    ..Default::default()
                },
            )
        };
        let mut evidence = SearchRequest::new("Cedar", Default::default());
        evidence.transactions = solstone_core_indexer_query::TransactionSearch::Exclude;
        let matches = solstone_core_indexer_query::search(
            root,
            OwnerBoundary,
            &evidence,
            "2025-02-21".parse().unwrap(),
        )
        .unwrap();
        assert_eq!(matches.results.len(), 6);
        let all = body_to_json(search("Cedar", false)).await;
        assert_eq!(all["total"], 8, "{all}");
        let filtered = body_to_json(search("Cedar", true)).await;
        assert_eq!(filtered["total"], 2, "{filtered}");
        assert_eq!(filtered["days"][0]["results"].as_array().unwrap().len(), 2);
        assert_eq!(body_to_json(search("4.75", true)).await["total"], 1);
        assert_eq!(body_to_json(search("", true)).await["total"], 2);
        for (day, count) in [("20250220", 2), ("20250221", 0)] {
            let query = SearchQuery {
                owner_view: true,
                transactions: true,
                day_from: Some(day.into()),
                day_to: Some(day.into()),
                ..Default::default()
            };
            let body = body_to_json(search_response(root.to_path_buf(), query)).await;
            assert_eq!(body["total"], count, "{body}");
        }
        let rows = dir.join("transaction_rows.jsonl");
        let original = std::fs::read_to_string(&rows).unwrap();
        std::fs::write(&rows, original.replace("4.7500", "4.7501")).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        assert_eq!(body_to_json(search("4.75", true)).await["total"], 0);
        assert_eq!(body_to_json(search("4.7501", true)).await["total"], 1);
        std::fs::remove_file(rows).unwrap();
        assert_eq!(body_to_json(search("Cedar", true)).await["total"], 0);
    }

    #[tokio::test]
    async fn screen_text_search_hit_citation_and_digest_filtering() {
        let root = std::env::temp_dir().join(format!(
            "solstone-test-search-screentext-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let screen_dir = root.join("chronicle/20260101/default/100000_60/talents");
        std::fs::create_dir_all(&screen_dir).unwrap();
        let screen_file = screen_dir.join("screen_text.md");
        let audio_file = screen_dir.join("audio.md");
        let mut screen_record = "## 00:12 · terminal\n".to_owned();
        solstone_core_format::content::screen_text::append_screen_text_line(
            &mut screen_record,
            "screen test content, & <img src=x> &lt;tag&gt;",
        );
        std::fs::write(&screen_file, &screen_record).unwrap();
        std::fs::write(&audio_file, "audio test content\n").unwrap();

        solstone_core_indexer_store::scan::scan_journal(&root, true).unwrap();

        // 1. Timed hit has segment and minute; hit with no offset omits both
        let resp = search_response(
            root.clone(),
            SearchQuery {
                q: Some("content".to_string()),
                ..Default::default()
            },
        );
        let val = body_to_json(resp).await;
        let days = val["days"].as_array().unwrap();
        let day_0 = &days[0];
        let hits = day_0["results"].as_array().unwrap();
        assert_eq!(hits.len(), 2);

        let screen_hit = hits
            .iter()
            .find(|h| h["path"].as_str().unwrap().ends_with("screen_text.md"))
            .unwrap();
        assert_eq!(screen_hit["segment"], "100000_60");
        assert_eq!(screen_hit["minute"], "00:12");
        // When it was on screen: the segment's 10:00:00 start plus 12 s.
        assert_eq!(screen_hit["time"], "10:00:12");
        assert!(screen_hit.get("group_offset_ms").is_none());
        assert_eq!(
            screen_hit["text"],
            "10:00:12 · terminal screen test <strong>content</strong>, &amp; &lt;img src=x&gt; &amp;lt;tag&amp;gt;"
        );
        assert_eq!(
            std::fs::read_to_string(&screen_file).unwrap(),
            screen_record
        );
        let entry = body_to_json(
            entry_api(
                root.clone(),
                Query(EntryQuery {
                    path: screen_hit["path"].as_str().unwrap().to_owned(),
                    idx: screen_hit["idx"].as_i64().unwrap(),
                    entry_id: screen_hit["entry_id"].as_i64().unwrap(),
                }),
                ENGLISH,
            )
            .await,
        )
        .await;
        // The owner reads the entry as text. The card says when, so it doesn't;
        // the stored file stays literal Markdown with its offset (checked above).
        assert_eq!(
            entry["content"],
            "## terminal\n- screen test content, & <img src=x> &lt;tag&gt;"
        );
        // Only the screen's line has this word. A word both have is one result
        // for the owner, who sees a moment once.
        let owner = body_to_json(search_response(
            root.clone(),
            SearchQuery {
                q: Some("img".to_string()),
                owner_view: true,
                ..Default::default()
            },
        ))
        .await;
        let owner_hit = owner["days"][0]["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|h| h["path"].as_str().unwrap().ends_with("screen_text.md"))
            .unwrap();
        assert_eq!(owner_hit["time"], "10:00:12");
        assert!(
            owner_hit["text"]
                .as_str()
                .unwrap()
                .starts_with("terminal screen test "),
            "{owner_hit}"
        );

        let audio_hit = hits
            .iter()
            .find(|h| h["path"].as_str().unwrap().ends_with("audio.md"))
            .unwrap();
        assert!(audio_hit.get("segment").is_none());
        assert!(audio_hit.get("minute").is_none());
        assert!(audio_hit.get("group_offset_ms").is_none());

        // 2. Digest mismatch omits the hit
        std::fs::write(&screen_file, "modified content that does not match digest").unwrap();
        let resp2 = search_response(
            root.clone(),
            SearchQuery {
                q: Some("content".to_string()),
                ..Default::default()
            },
        );
        let val2 = body_to_json(resp2).await;
        let days2 = val2["days"].as_array().unwrap();
        let hits2 = days2[0]["results"].as_array().unwrap();
        assert_eq!(hits2.len(), 1);
        assert!(hits2[0]["path"].as_str().unwrap().ends_with("audio.md"));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn an_exact_name_offers_the_entity_and_never_one_it_should_not() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let entity = |id: &str, record: Value| {
            let path = root.join("entities").join(id);
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("entity.json"), record.to_string()).unwrap();
        };
        entity(
            "ada",
            json!({"id":"ada","name":"Zoë Reyes","type":"Person","aka":["Addie", "Reyes, Zoë"]}),
        );
        entity("shed", json!({"id":"shed","name":"Addie","type":"Project"}));
        entity(
            "kin",
            json!({"id":"kin","name":"Zoe Reyes Lane","type":"Person"}),
        );
        entity(
            "gone",
            json!({"id":"gone","name":"Zoe Reyes","type":"Person","blocked":true}),
        );
        entity(
            "later",
            json!({"id":"later","name":"Zoe Reyes","type":"Person"}),
        );
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        // Hidden after it was indexed.
        entity(
            "later",
            json!({"id":"later","name":"Zoe Reyes","type":"Person","blocked":true}),
        );

        let offered = |q: &str, owner_view: bool, offset: usize, transactions: bool| {
            let query = SearchQuery {
                q: Some(q.to_owned()),
                owner_view,
                offset: Some(offset),
                transactions,
                ..Default::default()
            };
            let root = root.to_path_buf();
            async move {
                body_to_json(search_response(root, query)).await["entities"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|row| row["id"].as_str().unwrap().to_owned())
                    .collect::<Vec<_>>()
            }
        };
        assert_eq!(offered("  zoe  REYES", true, 0, false).await, ["ada"]);
        assert_eq!(offered("\"Zoë Reyes\"", true, 0, false).await, ["ada"]);
        // A name comes before another entity's other name.
        assert_eq!(offered("addie", true, 0, false).await, ["shed", "ada"]);
        assert_eq!(offered("reyes, zoe", true, 0, false).await, ["ada"]);
        assert!(offered("zoe", true, 0, false).await.is_empty());
        assert!(offered("person", true, 0, false).await.is_empty());
        assert!(offered("addie shed", true, 0, false).await.is_empty());
        assert!(offered("addie", false, 0, false).await.is_empty());
        assert!(offered("addie", true, 20, false).await.is_empty());
        assert!(offered("addie", true, 0, true).await.is_empty());
        // While an update is still filling the lookup by path, the card is the same.
        rusqlite::Connection::open(solstone_core_indexer_store::db::db_path(root))
            .unwrap()
            .execute("UPDATE chunk_source_readiness SET ready = 0", [])
            .unwrap();
        assert_eq!(offered("zoe reyes", true, 0, false).await, ["ada"]);

        // An entry with no day is never listed for the owner, so it isn't counted.
        let total = |owner_view| {
            let query = SearchQuery {
                q: Some("addie".into()),
                owner_view,
                ..Default::default()
            };
            search_response(root.to_path_buf(), query)
        };
        assert_eq!(body_to_json(total(true)).await["total"], 0);
        assert_ne!(body_to_json(total(false)).await["total"], 0);
    }

    fn write(root: &std::path::Path, path: &str, text: &str) {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    async fn owner_search(root: &std::path::Path, q: &str, locale: &str) -> Value {
        let query = SearchQuery {
            q: Some(q.to_owned()),
            owner_view: true,
            ..Default::default()
        };
        body_to_json(search_response_in(root.to_path_buf(), query, locale)).await
    }

    #[tokio::test]
    async fn a_searched_name_is_marked_and_offered_by_the_shared_table() {
        let table: Vec<Value> = serde_json::from_str(include_str!(
            "../../solstone-core-indexer-query/tests/fixtures/searched_names.json"
        ))
        .unwrap();
        for row in table {
            let [query, name] = ["query", "name"].map(|field| row[field].as_str().unwrap());
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            let entity = json!({"id": "one", "name": name, "type": "Person"});
            write(root, "entities/one/entity.json", &entity.to_string());
            let entry = format!("Met {name} there.");
            write(
                root,
                "chronicle/20260102/desk/100000_300/talents/a.md",
                &entry,
            );
            solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
            let found = owner_search(root, query, ENGLISH).await;
            assert_eq!(
                found["entities"].is_array(),
                row["named"].as_bool().unwrap(),
                "{query} for {name}"
            );
            let shown = found["days"][0]["results"][0]["text"].as_str();
            let marks: Vec<&str> = shown
                .unwrap_or_default()
                .split("<strong>")
                .skip(1)
                .map(|rest| rest.split_once("</strong>").unwrap().0)
                .collect();
            let wanted = row["marks"].as_array().unwrap();
            assert_eq!(&marks, wanted, "{query} in {shown:?}");
            if !wanted.is_empty() {
                assert_eq!(
                    found["relaxed"].as_bool(),
                    Some(row["broader"].as_bool().unwrap_or(false)),
                    "{query}"
                );
            }
        }
    }

    #[tokio::test]
    async fn after_a_broader_search_only_the_words_it_used_are_marked() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let early = "reports ".to_owned() + &"plain words about nothing much ".repeat(20);
        write(
            root,
            "chronicle/20260102/desk/100000_300/talents/a.md",
            &format!("The burn is planned. {early} glazing the kiln at last."),
        );
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let shown = async |q: &str| {
            let found = owner_search(root, q, ENGLISH).await;
            let text = found["days"][0]["results"][0]["text"].as_str();
            (
                found["relaxed"].as_bool().unwrap(),
                text.unwrap_or_default().to_owned(),
            )
        };
        // The journal has no "glazin", so the search is for how a word begins.
        let (relaxed, text) = shown("glazin").await;
        assert!(
            relaxed && text.contains("<strong>glazin</strong>g the kiln"),
            "{text}"
        );
        // A long entry opens where the search really matched.
        let (relaxed, text) = shown("what about the kiln").await;
        assert!(relaxed && text.starts_with('\u{2026}'), "{text}");
        assert_eq!(text.matches("<strong>").count(), 1, "{text}");
        assert!(text.contains("the <strong>kiln</strong> at last"), "{text}");
    }

    #[tokio::test]
    async fn a_possible_name_is_shown_as_its_person_is_called_now() {
        use solstone_core_possible_names::{Sidecar, SidecarEntry, SidecarSource, source_sha256};

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let name = |name: &str| {
            let entity = json!({"id": "jen", "name": name, "type": "Person"});
            write(root, "entities/jen/entity.json", &entity.to_string());
        };
        name("Jennifer Smyth");
        write(root, "facets/work/facet.json", r#"{"title":"Work"}"#);
        write(
            root,
            "facets/work/entities/jen/entity.json",
            r#"{"entity_id":"jen"}"#,
        );
        let segment = "chronicle/20260102/desk/090000_300";
        write(
            root,
            &format!("{segment}/talents/facets.json"),
            r#"[{"facet":"work"}]"#,
        );
        let line = json!({"start": "00:00:01", "speaker": 1, "text": "ask Jenifer Smyth to call"});
        write(
            root,
            &format!("{segment}/audio.jsonl"),
            &format!("{{\"raw\":\"audio.flac\"}}\n{line}\n"),
        );
        let segment = root.join(segment);
        let source = SidecarSource {
            file: "audio.jsonl".to_owned(),
            sha256: source_sha256(&segment, "audio.jsonl").unwrap(),
        };
        let heard = SidecarEntry {
            sentence: 1,
            start_byte: 4,
            end_byte: 17,
            heard: "Jenifer Smyth".to_owned(),
            entity_id: "jen".to_owned(),
            name: "Jennifer Smyth".to_owned(),
        };
        let sidecar = Sidecar::new("test-1", source, "rev", 1, vec![heard]);
        solstone_core_possible_names::write(&segment, &sidecar).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();

        let shown = async |q: &str, owner_view: bool, locale: &str| {
            let query = SearchQuery {
                q: Some(q.to_owned()),
                owner_view,
                ..Default::default()
            };
            let found = search_response_in(root.to_path_buf(), query, locale);
            let found = body_to_json(found).await;
            let results = found["days"][0]["results"].as_array().unwrap();
            let mut names = results.iter().filter(|hit| hit["possible_name"] == true);
            let hit = names.next().unwrap_or_else(|| panic!("{q}: {found}"));
            assert!(names.next().is_none(), "{q}: {found}");
            // Every word is on the card, so nothing opens the row as it was saved.
            assert_eq!(hit["whole"] == true, owner_view, "{hit}");
            hit["text"].as_str().unwrap().to_owned()
        };
        let text = shown("Smyth", true, ENGLISH).await;
        assert!(text.ends_with("Jennifer <strong>Smyth</strong>"), "{text}");

        // The row still holds the name it was saved with, and is found by it.
        name("Jennifer Smith");
        for (owner_view, locale) in [(true, ENGLISH), (true, "es"), (false, ENGLISH)] {
            let text = shown("Smyth", owner_view, locale).await;
            assert!(text.ends_with("Jennifer Smith"), "{locale}: {text}");
            let text = shown("Jennifer Smyth", owner_view, locale).await;
            assert!(
                text.ends_with("<strong>Jennifer</strong> Smith"),
                "{locale}: {text}"
            );
        }
    }

    #[tokio::test]
    async fn a_note_is_listed_under_its_day_and_leads_to_the_person_it_is_about() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        // Renamed since: the folder keeps the first name.
        write(
            root,
            "entities/ada/entity.json",
            r#"{"id":"ada","name":"Ada Reyes","type":"Person"}"#,
        );
        write(
            root,
            "facets/work/entities/addie/entity.json",
            r#"{"entity_id":"ada","description":"Runs the studio."}"#,
        );
        write(
            root,
            "facets/work/entities/addie/observations.jsonl",
            "{\"content\":\"Prefers marigold tea\",\"source_day\":\"20260105\"}\n\
             {\"content\":\"Keeps marigold seeds\",\"observed_at\":1767787200000}\n",
        );
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let found = owner_search(root, "marigold", ENGLISH).await;
        let listed: Vec<_> = found["days"]
            .as_array()
            .unwrap()
            .iter()
            .map(|day| {
                let hit = &day["results"][0];
                assert_eq!(hit["entity"], json!({"id": "ada", "name": "Ada Reyes"}));
                [&day["day"], &hit["text"]].map(|value| value.as_str().unwrap().to_owned())
            })
            .collect();
        assert_eq!(
            listed,
            [
                ["20260107", "Keeps <strong>marigold</strong> seeds"],
                ["20260105", "Prefers <strong>marigold</strong> tea"],
            ]
        );
        // Hidden since it was indexed: its name isn't given.
        write(
            root,
            "entities/ada/entity.json",
            r#"{"id":"ada","name":"Ada Reyes","type":"Person","blocked":true}"#,
        );
        let found = owner_search(root, "marigold", ENGLISH).await;
        assert!(!found.to_string().contains("Ada Reyes"), "{found}");
    }

    #[tokio::test]
    async fn a_days_note_leads_to_the_one_entity_of_that_name() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let entity = |id: &str, name: &str, blocked: bool| {
            let record = json!({"id": id, "name": name, "type": "Person", "blocked": blocked});
            write(
                root,
                &format!("entities/{id}/entity.json"),
                &record.to_string(),
            );
        };
        entity("ada", "Ada Reyes", false);
        // Hidden: the note still says what was written that day, and leads nowhere.
        entity("sam", "Sam Ito", true);
        entity("lee_1", "Lee Park", false);
        entity("lee_2", "Lee Park", false);
        let note = |name: &str| {
            json!({"type": "Person", "name": name, "description": "Brought marigold tea"})
                .to_string()
        };
        write(
            root,
            "facets/work/entities/20260105.jsonl",
            &["Ada Reyes", "Sam Ito", "Lee Park", "Someone New"]
                .map(note)
                .join("\n"),
        );
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let found = owner_search(root, "marigold", ENGLISH).await;
        let mut listed: Vec<_> = found["days"][0]["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|hit| {
                assert_eq!(hit["lines"][1], "Brought <strong>marigold</strong> tea");
                (
                    hit["lines"][0].as_str().unwrap().to_owned(),
                    hit["entity"]["id"].as_str(),
                )
            })
            .collect();
        listed.sort();
        assert_eq!(
            listed,
            [
                ("Ada Reyes (person)".to_owned(), Some("ada")),
                ("Lee Park (person)".to_owned(), None),
                ("Sam Ito (person)".to_owned(), None),
                ("Someone New (person)".to_owned(), None),
            ]
        );
    }

    #[tokio::test]
    async fn a_type_reads_in_the_owners_words_and_is_stored_in_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(
            root,
            "entities/acme/entity.json",
            r#"{"id":"acme","name":"Acme (West)","type":"Company"}"#,
        );
        write(
            root,
            "facets/work/entities/acme/entity.json",
            r#"{"entity_id":"acme","description":"Makes hinges (Company)","last_seen":"20260105"}"#,
        );
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        for (locale, word) in [(ENGLISH, "organization"), ("fr", "organisation")] {
            let found = owner_search(root, "hinges", locale).await;
            assert_eq!(
                found["days"][0]["results"][0]["text"],
                format!("Acme (West) ({word}) Makes <strong>hinges</strong> (Company)")
            );
            assert_eq!(
                found["days"][0]["results"][0]["lines"],
                json!([
                    format!("Acme (West) ({word})"),
                    "Makes <strong>hinges</strong> (Company)"
                ])
            );
        }
        let agent = SearchQuery {
            q: Some("hinges".into()),
            ..Default::default()
        };
        let stored = body_to_json(search_response(root.to_path_buf(), agent)).await;
        let stored = stored["days"][0]["results"][0]["text"].as_str().unwrap();
        assert!(stored.starts_with("Acme (West) (Company) "), "{stored}");
    }

    #[tokio::test]
    async fn an_experience_result_says_where_its_page_is() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let path = "facets/work/experiences/20260105.jsonl";
        let experience = |id: &str, title: &str| {
            json!({
                "id": id, "title": title, "primary_facet": "work", "anchor_day": "20260105",
                "started_at": "2026-01-05T09:00:00", "summary": "Fired the kiln.",
            })
            .to_string()
                + "\n"
        };
        let first = experience("exp-1", "Studio day");
        write(root, path, &first);
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let listed = async || {
            let found = owner_search(root, "kiln", ENGLISH).await;
            let mut listed: Vec<Value> = (found["days"].as_array().unwrap().iter())
                .flat_map(|day| day["results"].as_array().unwrap())
                .map(|hit| {
                    let text = hit["text"].as_str().unwrap();
                    json!([hit["experience"], text.contains("Studio day")])
                })
                .collect();
            listed.sort_by_key(Value::to_string);
            listed
        };
        let page = |id: &str| json!({"id": id, "facet": "work", "day": "20260105"});
        assert_eq!(listed().await, [json!([page("exp-1"), true])]);
        // Another in its place in the file.
        write(root, path, &(experience("exp-0", "Early walk") + &first));
        assert!(listed().await.is_empty());
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        assert_eq!(
            listed().await,
            [json!([page("exp-0"), false]), json!([page("exp-1"), true])]
        );
    }

    #[tokio::test]
    async fn a_day_whose_matches_have_all_changed_is_not_listed_or_counted() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let screen = |day: &str| format!("chronicle/{day}/desk/100000_300/talents/screen_text.md");
        for day in ["20260102", "20260103"] {
            write(root, &screen(day), "### 0:00\n\nkiln schedule\n");
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let counted = async || {
            let found = owner_search(root, "kiln", ENGLISH).await;
            let days: Vec<_> = found["days"]
                .as_array()
                .unwrap()
                .iter()
                .map(|day| day["day"].as_str().unwrap().to_owned())
                .collect();
            (days, found["total"].clone(), found["total_days"].clone())
        };
        let both = vec!["20260103".to_owned(), "20260102".to_owned()];
        assert_eq!(counted().await, (both, json!(2), json!(2)));
        write(root, &screen("20260103"), "### 0:00\n\nsomething else\n");
        assert_eq!(
            counted().await,
            (vec!["20260102".to_owned()], json!(1), json!(1))
        );
    }

    #[tokio::test]
    async fn a_note_on_a_person_shows_no_path_in_results_or_when_opened() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let path = root.join("facets/work/entities/20260101.jsonl");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            "{\"id\":\"ada\",\"type\":\"Person\",\"name\":\"Ada Reyes\",\"description\":\"Painted the porch.\",\"described_by\":\"20260101/desk/120000_65\",\"segments\":[\"20260101/desk/120000_65\"]}\n",
        )
        .unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let search = |owner_view| {
            search_response(
                root.to_path_buf(),
                SearchQuery {
                    q: Some("porch".into()),
                    owner_view,
                    ..Default::default()
                },
            )
        };
        let owner = body_to_json(search(true)).await;
        let hit = &owner["days"][0]["results"][0];
        assert_eq!(
            hit["text"],
            "person: Ada Reyes · Painted the <strong>porch</strong>."
        );
        let entry = body_to_json(
            entry_api(
                root.to_path_buf(),
                Query(EntryQuery {
                    path: hit["path"].as_str().unwrap().to_owned(),
                    idx: hit["idx"].as_i64().unwrap(),
                    entry_id: hit["entry_id"].as_i64().unwrap(),
                }),
                ENGLISH,
            )
            .await,
        )
        .await;
        assert_eq!(
            entry["content"],
            "### person: Ada Reyes\n\nPainted the porch."
        );
        // An agent still reads where the note came from.
        let agent = body_to_json(search(false)).await;
        assert!(
            agent["days"][0]["results"][0]["text"]
                .as_str()
                .unwrap()
                .contains("20260101/desk/120000_65")
        );
    }

    #[tokio::test]
    async fn structured_families_project_for_owner_locale_while_keeping_english_index() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workout_path = root.join("chronicle/20261004/import.strava/070200_300/workout.json");
        std::fs::create_dir_all(workout_path.parent().unwrap()).unwrap();
        std::fs::write(
            &workout_path,
            r#"{"tile":{"index":0,"count":1},"workout":{"name":"Creek Run","type":"Run","start":"2026-10-04T07:02:00-06:00","elapsed_seconds":2880,"distance_m":10200.0}}"#,
        )
        .unwrap();
        let event_path = root.join("facets/work/events/20261004.jsonl");
        std::fs::create_dir_all(event_path.parent().unwrap()).unwrap();
        std::fs::write(
            &event_path,
            "{\"title\":\"Creek Planning\",\"type\":\"meeting\",\"start\":\"09:00\",\"end\":\"10:00\",\"occurred\":true}\n",
        )
        .unwrap();
        let activity_path = root.join("facets/work/activities/20261004.jsonl");
        std::fs::create_dir_all(activity_path.parent().unwrap()).unwrap();
        std::fs::write(
            &activity_path,
            "{\"id\":\"a1\",\"title\":\"Creek Sync\",\"activity\":\"meeting\",\"facet\":\"work\",\"day\":\"20261004\",\"created_at\":1791118920000}\n",
        )
        .unwrap();

        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();

        let locale = solstone_core_convey_http::window_catalog::packaged_locale(Some("en-XA"));
        let owner = body_to_json(search_response_in(
            root.to_path_buf(),
            SearchQuery {
                q: Some("Creek".into()),
                owner_view: true,
                ..Default::default()
            },
            locale,
        ))
        .await;
        let agent = body_to_json(search_response_in(
            root.to_path_buf(),
            SearchQuery {
                q: Some("Creek".into()),
                owner_view: false,
                ..Default::default()
            },
            locale,
        ))
        .await;
        let owner_hits = owner["days"][0]["results"].as_array().unwrap();
        let agent_hits = agent["days"][0]["results"].as_array().unwrap();
        assert_eq!(owner_hits.len(), 3);
        assert_eq!(agent_hits.len(), 3);

        for path_suffix in [
            "workout.json",
            "events/20261004.jsonl",
            "activities/20261004.jsonl",
        ] {
            let oh = owner_hits
                .iter()
                .find(|h| h["path"].as_str().unwrap().ends_with(path_suffix))
                .expect(path_suffix);
            let ah = agent_hits
                .iter()
                .find(|h| h["path"].as_str().unwrap().ends_with(path_suffix))
                .expect(path_suffix);
            let entry_owner = body_to_json(
                entry_api(
                    root.to_path_buf(),
                    Query(EntryQuery {
                        path: oh["path"].as_str().unwrap().into(),
                        idx: oh["idx"].as_i64().unwrap(),
                        entry_id: oh["entry_id"].as_i64().unwrap(),
                    }),
                    locale,
                )
                .await,
            )
            .await;
            let entry_raw = body_to_json(
                read_api(
                    root.to_path_buf(),
                    Query(ReadQuery {
                        path: Some(oh["path"].as_str().unwrap().into()),
                        idx: Some(oh["idx"].as_i64().unwrap()),
                        entry_id: Some(oh["entry_id"].as_i64().unwrap()),
                        ..Default::default()
                    }),
                    locale,
                )
                .await,
            )
            .await;
            if path_suffix.starts_with("activities/") {
                // The owner reads what it says, in any language, and an agent
                // reads the stored record.
                assert_eq!(oh["text"], "<strong>Creek</strong> Sync");
                assert_eq!(entry_owner["content"], "### Creek Sync");
                assert_ne!(ah["text"], oh["text"]);
                assert_ne!(entry_raw["content"], entry_owner["content"]);
            } else if locale == ENGLISH {
                assert_eq!(oh["text"], ah["text"]);
                assert_eq!(entry_owner["content"], entry_raw["content"]);
            } else {
                assert_ne!(
                    oh["text"], ah["text"],
                    "expected localized hit for {path_suffix}"
                );
                assert_ne!(
                    entry_owner["content"], entry_raw["content"],
                    "expected localized entry for {path_suffix}"
                );
                if path_suffix != "workout.json" {
                    assert_ne!(
                        oh["agent_label"].as_str().unwrap(),
                        agent_label(oh["agent"].as_str().unwrap()),
                        "expected localized agent_label for {path_suffix}"
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn search_status_distinguishes_absent_rebuilding_ready_behind_and_failing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let day1 = root.join("chronicle/20261004/talents");
        std::fs::create_dir_all(&day1).unwrap();
        std::fs::write(day1.join("flow.md"), "# Flow\n\nharbor planning notes\n").unwrap();

        // 1. DB absent with waiting entries and no queued build -> "absent"
        let absent = body_to_json(status_api(root.to_path_buf(), ENGLISH).await).await;
        assert_eq!(absent["state"], "absent");
        assert!(absent["pending_changes"].as_u64().unwrap() >= 1);
        assert_eq!(absent["indexed"], 0);
        assert_eq!(absent["retained_prune_guarded"], false);
        assert_eq!(absent["edges_failed"], false);

        // 2. DB absent with @scan-full queued -> "rebuilding"
        solstone_core_indexer_todo::enqueue_token_now(
            root,
            solstone_core_indexer_todo::Token::ScanFull,
        )
        .unwrap();
        let rebuilding_scan = body_to_json(status_api(root.to_path_buf(), ENGLISH).await).await;
        assert_eq!(rebuilding_scan["state"], "rebuilding");

        // Clear @scan-full and verify @rebuild alone also reports "rebuilding"
        std::fs::remove_dir_all(root.join("indexer/todo")).unwrap();
        solstone_core_indexer_todo::enqueue_token_now(
            root,
            solstone_core_indexer_todo::Token::Rebuild,
        )
        .unwrap();
        let rebuilding_token = body_to_json(status_api(root.to_path_buf(), ENGLISH).await).await;
        assert_eq!(rebuilding_token["state"], "rebuilding");
        std::fs::remove_dir_all(root.join("indexer/todo")).unwrap();

        // 3. Full index scan -> "ready"
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let ready = body_to_json(status_api(root.to_path_buf(), ENGLISH).await).await;
        assert_eq!(ready["state"], "ready");
        assert_eq!(ready["pending_changes"], 0);
        assert!(ready["indexed"].as_u64().unwrap() >= 1);

        // 4. A file that has only just arrived is on its way -> still "ready",
        // with pending_changes > 0. What nothing on disk dates is said at once (5).
        let day2 = root.join("chronicle/20261005/talents");
        std::fs::create_dir_all(&day2).unwrap();
        std::fs::write(day2.join("plan.md"), "# Plan\n\ndockyard follow up\n").unwrap();
        let arriving = body_to_json(status_api(root.to_path_buf(), ENGLISH).await).await;
        assert_eq!(arriving["state"], "ready");
        assert!(arriving["pending_changes"].as_u64().unwrap() >= 1);

        // 5. Index 3 days, remove 2 days and run a light scan so mass-disappearance guard
        // retains their rows -> "behind" with pending_changes == 0, retained > 0, guarded == true
        let day3 = root.join("chronicle/20261006/talents");
        std::fs::create_dir_all(&day3).unwrap();
        std::fs::write(day3.join("notes.md"), "# Notes\n\nshipyard log\n").unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        std::fs::remove_dir_all(root.join("chronicle/20261005")).unwrap();
        std::fs::remove_dir_all(root.join("chronicle/20261006")).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, false).unwrap();
        let behind_retained = body_to_json(status_api(root.to_path_buf(), ENGLISH).await).await;
        assert_eq!(behind_retained["state"], "behind");
        assert_eq!(behind_retained["pending_changes"], 0);
        assert!(behind_retained["retained"].as_u64().unwrap() >= 2);
        assert_eq!(behind_retained["retained_prune_guarded"], true);

        // 6. Corrupt SQLite file -> "failing"
        std::fs::write(root.join("indexer/journal.sqlite"), b"not a sqlite file").unwrap();
        let failing = body_to_json(status_api(root.to_path_buf(), ENGLISH).await).await;
        assert_eq!(failing["state"], "failing");
    }

    /// A day's places as their writer saves them, with what puts them in the
    /// owner's language.
    fn write_places(root: &std::path::Path, day: &str, lines: &[location_day::Copy]) {
        use solstone_core_format::stored_markdown::{Document, Message};
        let message = |copy| Message::LocationDay {
            copy: Box::new(copy),
        };
        let path = root.join(format!("chronicle/{day}/location.md"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut document = Document::plain("# ".into());
        document.push_message(message(location_day::Copy::Heading {
            date: jiff::civil::Date::strptime("%Y%m%d", day).unwrap(),
        }));
        document.push_str("\n\n");
        for line in lines {
            document.push_str("- ");
            document.push_message(message(line.clone()));
            document.push_str("\n");
        }
        std::fs::write(&path, document.as_bytes()).unwrap();
        document.save_display_receipt(&path).unwrap();
    }

    fn iphone() -> location_day::Device<String> {
        location_day::Device {
            word: location_day::DeviceWord::from_source("iphone"),
            name: None,
        }
    }

    fn at(clock: &str) -> location_day::Moment<String> {
        location_day::Moment {
            month_day: None,
            clock: clock.to_owned(),
        }
    }

    fn reading(area: location_day::Area<String>, clock: &str) -> location_day::Copy {
        location_day::Copy::Readings {
            area: Some(area),
            first: at(clock),
            last: None,
            count: 1,
            approximate: false,
            device: iphone(),
        }
    }

    const FERNHOLLOW: &str = "Fernhollow, Oregon, United States";

    /// One reading every five minutes from 01:00, in the town or near it.
    fn readings_all_night(count: usize) -> Vec<(String, location_day::Copy)> {
        use location_day::Area;
        (0..count)
            .map(|n| {
                let clock = format!("{:02}:{:02}", 1 + n / 12, n % 12 * 5);
                let area = if n % 3 == 0 { Area::Near } else { Area::Inside };
                let line = reading(area(FERNHOLLOW.to_owned()), &clock);
                (clock, line)
            })
            .collect()
    }

    /// The results of one day for any number shown: the same counts, and the
    /// same results in the same order, each once.
    async fn one_day(root: &std::path::Path, q: &str, locale: &str, total: usize) -> Vec<Value> {
        let search = |limit: usize| {
            body_to_json(search_response_in(
                root.to_path_buf(),
                SearchQuery {
                    q: Some(q.to_owned()),
                    owner_view: true,
                    limit: Some(limit),
                    ..Default::default()
                },
                locale,
            ))
        };
        let results = |found: &Value| found["days"][0]["results"].as_array().unwrap().clone();
        let all = results(&search(100).await);
        let rows: std::collections::BTreeSet<_> = all
            .iter()
            .map(|hit| hit["entry_id"].as_i64().unwrap())
            .collect();
        assert_eq!((all.len(), rows.len()), (total, total), "{q}: {all:?}");
        for limit in [1, 2, 5, 100] {
            let found = search(limit).await;
            let day = &found["days"][0];
            assert_eq!(
                [&found["total"], &day["total"], &day["showing"]],
                [total, total, limit.min(total)],
                "{q}, {limit}"
            );
            assert_eq!(results(&found), all[..limit.min(total)], "{q}, {limit}");
        }
        all
    }

    #[tokio::test]
    async fn a_place_is_one_result_and_each_of_its_times_opens_its_own_map_row() {
        use location_day::{Area, Copy, Landmarks, Location};
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let town = readings_all_night(60);
        let mut lines: Vec<_> = town.iter().map(|(_, line)| line.clone()).collect();
        for clock in ["09:00", "09:20"] {
            let millbrook = Area::Near("Millbrook, Oregon, United States".to_owned());
            lines.push(reading(millbrook, clock));
        }
        let cafe = Copy::Visit {
            location: Location {
                area: Area::Inside(FERNHOLLOW.to_owned()),
                landmarks: Some(Landmarks {
                    at: Some(("Corner Cafe".to_owned(), None)),
                    near: Vec::new(),
                }),
                owner_name: None,
                place_key: None,
            },
            arrival: Some(at("12:00")),
            departure: Some(at("12:40")),
            device: iphone(),
        };
        lines.push(cafe);
        write_places(root, "20260202", &lines);
        write(
            root,
            "chronicle/20260202/photos/130000_0/image_transcript.md",
            "A covered bridge on the river at Fernhollow.",
        );
        write(
            root,
            "chronicle/20260202/import.chatgpt/150000_300/conversation_transcript.jsonl",
            concat!(
                "{\"model\":\"test\"}\n",
                "{\"start\":\"00:00:01\",\"speaker\":\"Ari\",\"text\":\"Where to eat in Fernhollow?\"}\n",
            ),
        );
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();

        for locale in [ENGLISH, "fr", "ja"] {
            // The town, the cafe in it, the photo and the message.
            let found = one_day(root, "fernhollow", locale, 4).await;
            let [card] = found
                .iter()
                .filter(|hit| !hit["also"].is_null())
                .collect::<Vec<_>>()[..]
            else {
                panic!("{locale}: {found:?}")
            };
            // How many readings one of them was isn't said for all sixty.
            assert_eq!(
                card["text"], "<strong>Fernhollow</strong>, Oregon, United States",
                "{locale}"
            );
            let also = card["also"].as_array().unwrap();
            assert!(also.is_sorted_by_key(|at| at["time"].as_str().unwrap().to_owned()));
            let opened: BTreeMap<_, _> = std::iter::once(card)
                .chain(also)
                .map(|at| (at["time"].clone().to_string(), at["location_key"].clone()))
                .collect();
            let rows: BTreeMap<_, _> = town
                .iter()
                .map(|(clock, line)| {
                    let key = line.clone().indexed_key("20260202").unwrap();
                    (json!(format!("{clock}:00")).to_string(), json!(key))
                })
                .collect();
            assert_eq!((also.len(), opened), (59, rows), "{locale}");

            // A place by itself keeps its own words, which have its times.
            let found = one_day(root, "cafe", locale, 1).await;
            assert!(found[0]["also"].is_null() && found[0]["time"].is_null());
            assert!(found[0]["text"].as_str().unwrap().contains("12\u{1}40"));
            // Two towns and the cafe.
            one_day(root, "oregon", locale, 3).await;
        }

        // Every other reader gets every entry as it is.
        let plain = body_to_json(search_response(
            root.to_path_buf(),
            SearchQuery {
                q: Some("fernhollow".into()),
                limit: Some(100),
                ..Default::default()
            },
        ))
        .await;
        assert_eq!(plain["total"], 63);
        for hit in plain["days"][0]["results"].as_array().unwrap() {
            assert!(hit["also"].is_null() && hit["location_key"].is_null());
        }
    }

    #[tokio::test]
    async fn a_day_of_nothing_but_one_place_is_one_result() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let lines: Vec<_> = readings_all_night(30)
            .into_iter()
            .map(|(_, line)| line)
            .collect();
        write_places(root, "20260202", &lines);
        write_places(root, "20260203", &lines[..1]);
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let found = owner_search(root, "fernhollow", ENGLISH).await;
        assert_eq!(
            (&found["total"], &found["total_days"]),
            (&json!(2), &json!(2))
        );
        let [once, often] = [0, 1].map(|day| &found["days"][day]["results"][0]);
        assert_eq!(often["also"].as_array().unwrap().len(), 29);
        assert!(once["also"].is_null() && once["time"].is_null());
        // Words of the day's own heading still say why it matched.
        let headed = owner_search(root, "location fernhollow", ENGLISH).await;
        let text = headed["days"][1]["results"][0]["text"].as_str().unwrap();
        assert!(text.contains("<strong>location</strong>"), "{text}");
        assert!(text.contains("<strong>Fernhollow</strong>"), "{text}");
    }

    #[tokio::test]
    async fn a_days_summary_is_one_result_however_often_it_was_written() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let draft = |n: i64, words: &str| {
            json!({"ts": 1_770_000_000_000_i64 + n * 300_000, "title": "a day at the shed",
                "full_details": words})
            .to_string()
        };
        let mut drafts = vec![draft(
            0,
            "You mixed a cobalt glaze before the kiln was lit.",
        )];
        drafts.extend((1..40).map(|n| draft(n, "You lit the kiln and swept the shed.")));
        for day in ["20260202", "20260203"] {
            write(
                root,
                &format!("chronicle/{day}/talents/pulse.jsonl"),
                &drafts.join("\n"),
            );
        }
        for (n, words) in ["repaired", "cooled", "emptied", "painted", "closed", "sold"]
            .iter()
            .enumerate()
        {
            let path = format!("chronicle/20260203/desk/1{n}0000_300/talents/activity.md");
            write(root, &path, &format!("The kiln was {words}."));
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();

        // Only the first draft says this, and it is the one shown.
        let found = owner_search(root, "cobalt", ENGLISH).await;
        assert_eq!(
            (&found["total"], &found["total_days"]),
            (&json!(2), &json!(2))
        );
        let hit = &found["days"][0]["results"][0];
        assert!(
            hit["text"]
                .as_str()
                .unwrap()
                .contains("<strong>cobalt</strong>")
        );

        let found = owner_search(root, "kiln", ENGLISH).await;
        let days = found["days"].as_array().unwrap();
        let counts = |day: &Value| (day["total"].clone(), day["showing"].clone());
        assert_eq!(counts(&days[0]), (json!(7), json!(5)));
        assert_eq!(counts(&days[1]), (json!(1), json!(1)));
        assert_eq!(found["total"], 8);
        // The rest of the day has the summary once, and not its other times.
        let all = body_to_json(search_response(
            root.to_path_buf(),
            SearchQuery {
                q: Some("kiln".into()),
                owner_view: true,
                day_from: Some("20260203".into()),
                day_to: Some("20260203".into()),
                limit: Some(100),
                ..Default::default()
            },
        ))
        .await;
        let day = &all["days"][0];
        assert_eq!(counts(day), (json!(7), json!(7)));
        let results = day["results"].as_array().unwrap();
        assert_eq!(results[..5], *days[0]["results"].as_array().unwrap());
        let [summary] = results
            .iter()
            .filter(|hit| hit["agent"] == "pulse")
            .collect::<Vec<_>>()[..]
        else {
            panic!("{all}")
        };
        assert!(summary["also"].is_null() && summary["also_matched"].is_null());

        let plain = body_to_json(search_response(
            root.to_path_buf(),
            SearchQuery {
                q: Some("kiln".into()),
                ..Default::default()
            },
        ))
        .await;
        assert_eq!(plain["total"], 86);
    }
}
