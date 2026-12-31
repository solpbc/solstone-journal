// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Headless Convey JSON HTTP API routes for Experiences under `/app/activities/api/...`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use axum::{
    Json,
    body::Bytes,
    extract::{Path as RoutePath, RawQuery, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_facets::{
    ActivityRef, ExperienceActivitiesMutation, ExperienceDirectPatch, ExperienceMoment,
    ExperienceStoreError, FacetDeclarationSnapshot, HydratedExperience, PlacedRecord,
    ShareDetailPolicy, create_owner_experience, experience_needs_composition, get_experience,
    hydrate_experience, hydrate_experiences, list_declared_facet_names, list_experience_day_stems,
    list_experiences_in_range, load_experiences, load_experiences_overlapping_day,
    match_default_stream, mutate_experience_activities, observe_facet_declaration,
    place_activity_records, project_experience_for_share, resolve_default_stream,
    set_experience_hidden, update_experience_direct,
};
use solstone_core_journal_io::is_day_key;
use solstone_core_system::owner_ask::AskedExperience;
use solstone_core_time::{Precision, utc_z};

use super::{ACTOR_HEADER, ACTOR_OWNER, internal, invalid, not_found, query_value};
use crate::{Clock, http};

fn actor_from_headers(headers: &HeaderMap) -> String {
    headers
        .get(ACTOR_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(ACTOR_OWNER)
        .to_owned()
}

fn map_store_error(error: ExperienceStoreError) -> Response {
    match error {
        ExperienceStoreError::MissingExperience { id, .. } => not_found(id),
        ExperienceStoreError::InvalidDay(detail)
        | ExperienceStoreError::InvalidExperienceId(detail) => invalid(http::Detail::Raw(detail)),
        ExperienceStoreError::EmptyActivities => invalid(http::Detail::Raw(
            "an experience requires at least one constituent activity".to_owned(),
        )),
        ExperienceStoreError::Changed { id } => http::error(
            "experience_changed",
            "journal.window.facets.experiences.edit.save.error",
            http::Detail::Raw(id),
            StatusCode::CONFLICT,
        ),
        ExperienceStoreError::DestinationMuted { facet } => {
            invalid(http::Detail::Raw(format!("facet `{facet}` is muted")))
        }
        other => internal(other.to_string()),
    }
}

/// An Experience as the experiences page reads it.
#[derive(Serialize)]
struct ExperienceView {
    #[serde(flatten)]
    experience: HydratedExperience,
    /// It has no story yet, and an ask that is still to run will write one.
    story_pending: bool,
    /// Display only, keyed by position in hydrated.activities. A source found
    /// from recordings is not part of a saved reference or a link.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    activity_sources: BTreeMap<usize, String>,
}

/// `experiences` for the page. A story is pending only when an ask still owes
/// it: with no thinking engine chosen, on a day the owner stopped, or when the
/// asks can't be read, nothing says one is coming.
fn experience_views(root: &Path, experiences: Vec<HydratedExperience>) -> Vec<ExperienceView> {
    let storyless = |hydrated: &HydratedExperience| {
        hydrated.experience.summary.trim().is_empty() && hydrated.experience.moments.is_empty()
    };
    let asked = if experiences.iter().any(storyless) {
        story_asks(root)
    } else {
        BTreeMap::new()
    };
    experiences
        .into_iter()
        .map(|hydrated| {
            let row = &hydrated.experience;
            let story_pending = storyless(&hydrated)
                && asked
                    .get(&AskedExperience {
                        facet: row.primary_facet.clone(),
                        anchor_day: row.anchor_day.clone(),
                        experience_id: row.id.clone(),
                    })
                    .is_some_and(|asked_at| {
                        experience_needs_composition(
                            root,
                            &row.primary_facet,
                            &row.anchor_day,
                            &row.id,
                            *asked_at,
                        )
                        .unwrap_or(false)
                    });
            ExperienceView {
                experience: hydrated,
                story_pending,
                activity_sources: BTreeMap::new(),
            }
        })
        .collect()
}

fn experience_view(root: &Path, experience: HydratedExperience) -> Option<ExperienceView> {
    let mut view = experience_views(root, vec![experience]).pop()?;
    // Only the open story needs source labels. Resolve older activities in
    // one pass per recording day, with the same ambiguity rules as Activities.
    let mut days = BTreeMap::new();
    for (index, act) in view.experience.hydrated.activities.iter().enumerate() {
        let day = &act.ref_item.day;
        if !act.missing
            && act.stream.is_empty()
            && act.ref_item.stream.is_empty()
            && !act.segments.is_empty()
            && is_day_key(day)
        {
            let record = serde_json::Map::from_iter([("segments".to_owned(), json!(act.segments))]);
            days.entry(day)
                .or_insert_with(Vec::new)
                .push((index, act.facet.as_str(), record));
        }
    }
    for (day, rows) in days {
        let records: Vec<_> = rows
            .iter()
            .map(|(_, facet, record)| PlacedRecord { facet, record })
            .collect();
        for ((index, _, _), course) in rows.iter().zip(place_activity_records(root, day, &records))
        {
            if let Some(stream) = course.stream.filter(|name| name != "_default") {
                view.activity_sources.insert(*index, stream);
            }
        }
    }
    Some(view)
}

/// Every Experience an ask names, with when it was last asked for.
fn story_asks(root: &Path) -> BTreeMap<AskedExperience, i64> {
    let mut asked = BTreeMap::new();
    if solstone_core_journal_config::no_thinking_engine_chosen(root) {
        return asked;
    }
    let (Ok(asks), Ok(intents)) = (
        solstone_core_system::owner_ask::read(root),
        solstone_core_system::work_intent::read(root),
    ) else {
        return asked;
    };
    for ask in asks.into_values() {
        if intents
            .get(&ask.day)
            .is_some_and(|intent| intent.owner_stopped)
        {
            continue;
        }
        for experience in ask.experiences {
            let at = asked.entry(experience).or_insert(ask.created_at_ms);
            *at = (*at).max(ask.created_at_ms);
        }
    }
    asked
}

fn resolve_experience_facet(
    root: &Path,
    query: Option<&str>,
    anchor_day: &str,
    exp_id: &str,
) -> Result<String, Box<Response>> {
    if let Some(facet) = query_value(query, "facet").filter(|s| !s.is_empty()) {
        return Ok(facet);
    }
    let facets = list_declared_facet_names(root).map_err(|e| Box::new(internal(e.to_string())))?;
    let mut matches = Vec::new();
    for facet in facets {
        if get_experience(root, &facet, anchor_day, exp_id)
            .ok()
            .flatten()
            .is_some()
        {
            matches.push(facet);
        }
    }
    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(Box::new(not_found(exp_id.to_owned()))),
        _ => Err(Box::new(invalid(http::Detail::Raw(
            "facet query parameter is required when multiple facets match".to_owned(),
        )))),
    }
}

fn parse_share_tier(raw: Option<&str>) -> Result<ShareDetailPolicy, Box<Response>> {
    let token = raw.unwrap_or("overview");
    ShareDetailPolicy::parse_tier(token).ok_or_else(|| {
        let token = token.trim().to_lowercase();
        Box::new(invalid(http::Detail::Raw(format!(
            "unsupported share tier `{token}` (expected overview, moments, or full)"
        ))))
    })
}

fn unmuted_facets(root: &Path) -> Vec<String> {
    list_declared_facet_names(root)
        .unwrap_or_default()
        .into_iter()
        .filter(|facet| {
            observe_facet_declaration(root, facet)
                .ok()
                .flatten()
                .is_none_or(|d| d.muted != Some(true))
        })
        .collect()
}

fn facet_summary_json_from(
    facet_name: &str,
    decl: Option<&FacetDeclarationSnapshot>,
    count: usize,
) -> Value {
    match decl {
        Some(d) => {
            let title = if d.title.trim().is_empty() {
                facet_name.to_owned()
            } else {
                d.title.clone()
            };
            let icon = d.icon.as_deref().unwrap_or("");
            json!({
                "name": facet_name,
                "count": count,
                "title": title,
                "color": d.color,
                "emoji": d.emoji,
                "icon": icon,
                "icon_svg": solstone_core_convey_http::icons::svg(d.icon.as_deref()),
                "muted": d.muted.unwrap_or(false),
            })
        }
        None => json!({
            "name": facet_name,
            "count": count,
            "title": facet_name,
            "color": "",
            "emoji": "",
            "icon": "",
            "icon_svg": Value::Null,
            "muted": false,
        }),
    }
}

/// Non-hidden Experiences per anchor day across non-muted facets.
pub(super) fn experience_day_counts(root: &Path) -> BTreeMap<String, usize> {
    experience_day_counts_between(root, "00000000", "99999999")
}

/// Non-hidden Experiences per anchor day across non-muted facets within `[from, to]`.
///
/// Accepts lexical `YYYYMMDD` bounds including year sentinels such as `20260000..=20269999`
/// used by `/app/year/api/view`.
pub(super) fn experience_day_counts_between(
    root: &Path,
    from: &str,
    to: &str,
) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for facet in unmuted_facets(root) {
        let Ok(stems) = list_experience_day_stems(root, &facet) else {
            continue;
        };
        for day in stems {
            if day.as_str() < from || day.as_str() > to {
                continue;
            }
            if let Ok(rows) = load_experiences(root, &facet, &day, false) {
                let visible = rows.into_iter().filter(|row| !row.hidden).count();
                if visible > 0 {
                    *counts.entry(day).or_insert(0) += visible;
                }
            }
        }
    }
    counts
}

/// Years on or before `through` that hold at least one non-hidden Experience.
pub(super) fn experience_years(root: &Path, through: &str) -> BTreeSet<String> {
    let facets = unmuted_facets(root);
    let mut by_year: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for facet in &facets {
        if let Ok(stems) = list_experience_day_stems(root, facet) {
            for day in stems {
                if day.as_str() <= through
                    && let Some(year) = day.get(..4)
                {
                    by_year
                        .entry(year.to_owned())
                        .or_default()
                        .push((facet.clone(), day));
                }
            }
        }
    }
    by_year
        .into_iter()
        .filter(|(_, entries)| {
            entries.iter().any(|(facet, day)| {
                load_experiences(root, facet, day, false)
                    .map(|rows| !rows.is_empty())
                    .unwrap_or(false)
            })
        })
        .map(|(year, _)| year)
        .collect()
}

/// `GET /app/experiences/api/index?facet={slug}`
pub(super) async fn index(
    State((root, clock)): State<(PathBuf, Clock)>,
    RawQuery(query): RawQuery,
) -> Response {
    let filter_facet = query_value(query.as_deref(), "facet").filter(|s| !s.is_empty());
    spawn_blocking_response(OwnerReadRole::ExperiencesIndex, move || {
        let declared = match list_declared_facet_names(&root) {
            Ok(names) => names,
            Err(error) => return internal(error.to_string()),
        };
        let mut counts = BTreeMap::new();
        let mut declared_with_meta: Vec<(String, Option<FacetDeclarationSnapshot>, usize)> =
            Vec::with_capacity(declared.len());
        let mut hidden_count = 0_usize;
        for slug in declared {
            let decl = observe_facet_declaration(&root, &slug).ok().flatten();
            let is_muted = decl.as_ref().is_some_and(|d| d.muted == Some(true));
            let in_scope = match &filter_facet {
                Some(f) => f == &slug,
                None => !is_muted,
            };
            let rows = match list_experiences_in_range(&root, &slug, "00010101", "99991231", true) {
                Ok(rows) => rows,
                Err(error) => return map_store_error(error),
            };
            let mut visible_in_facet = 0_usize;
            for row in rows {
                if row.hidden {
                    if in_scope {
                        hidden_count += 1;
                    }
                } else {
                    visible_in_facet += 1;
                    if in_scope {
                        *counts.entry(row.anchor_day).or_insert(0) += 1;
                    }
                }
            }
            declared_with_meta.push((slug, decl, visible_in_facet));
        }
        let coverage = match (counts.keys().next(), counts.keys().next_back()) {
            (Some(start), Some(end)) => json!({ "start": start, "end": end }),
            _ => Value::Null,
        };
        let facets: Vec<Value> = declared_with_meta
            .iter()
            .map(|(slug, decl, c)| facet_summary_json_from(slug, decl.as_ref(), *c))
            .collect();
        let today = solstone_core_time::day_key(clock.now().date());
        Json(json!({
            "today": today,
            "coverage": coverage,
            "counts": counts,
            "hidden_count": hidden_count,
            "facets": facets,
        }))
        .into_response()
    })
    .await
}

/// `GET /app/activities/api/experiences?facet={slug}&before={day}&limit={n}&from={YYYYMMDD}&to={YYYYMMDD}&include_hidden=0|1`
pub(super) async fn list_range(
    State((root, _)): State<(PathBuf, Clock)>,
    RawQuery(query): RawQuery,
) -> Response {
    let from = query_value(query.as_deref(), "from").filter(|s| !s.is_empty());
    let to = query_value(query.as_deref(), "to").filter(|s| !s.is_empty());
    let before = query_value(query.as_deref(), "before").filter(|s| !s.is_empty());
    let limit = match query_value(query.as_deref(), "limit").filter(|s| !s.is_empty()) {
        Some(raw) => match raw.parse::<usize>() {
            Ok(n) if n > 0 => Some(n.min(500)),
            _ => {
                return invalid(http::Detail::Raw(format!(
                    "invalid limit `{raw}`: expected positive integer"
                )));
            }
        },
        None => None,
    };
    if let Some(ref d) = from
        && !is_day_key(d)
    {
        return super::invalid_day_not_found();
    }
    if let Some(ref d) = to
        && !is_day_key(d)
    {
        return super::invalid_day_not_found();
    }
    if let Some(ref d) = before
        && !is_day_key(d)
    {
        return super::invalid_day_not_found();
    }
    let facet = query_value(query.as_deref(), "facet").filter(|s| !s.is_empty());
    let include_hidden = query_value(query.as_deref(), "include_hidden").as_deref() == Some("1");
    spawn_blocking_response(OwnerReadRole::ExperiencesList, move || {
        let from_bound = from.as_deref().unwrap_or("00010101");
        let to_bound = to.as_deref().unwrap_or("99991231");
        let declared = match list_declared_facet_names(&root) {
            Ok(names) => names,
            Err(error) => return internal(error.to_string()),
        };
        let mut all = Vec::new();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut declared_with_meta: Vec<(String, Option<FacetDeclarationSnapshot>, usize)> =
            Vec::with_capacity(declared.len());
        let mut hidden_count = 0_usize;
        for slug in declared {
            let decl = observe_facet_declaration(&root, &slug).ok().flatten();
            let in_scope = match facet {
                Some(ref f) => f == &slug,
                None => decl.as_ref().is_none_or(|d| d.muted != Some(true)),
            };
            match list_experiences_in_range(&root, &slug, from_bound, to_bound, true) {
                Ok(rows) => {
                    let mut visible_in_facet = 0_usize;
                    for row in rows {
                        if row.hidden {
                            if in_scope {
                                hidden_count += 1;
                                if include_hidden {
                                    all.push(row);
                                }
                            }
                        } else {
                            visible_in_facet += 1;
                            if in_scope {
                                *counts.entry(row.anchor_day.clone()).or_insert(0) += 1;
                                all.push(row);
                            }
                        }
                    }
                    declared_with_meta.push((slug, decl, visible_in_facet));
                }
                Err(error) => return map_store_error(error),
            }
        }
        let facet_summaries: Vec<Value> = declared_with_meta
            .iter()
            .map(|(slug, decl, c)| facet_summary_json_from(slug, decl.as_ref(), *c))
            .collect();
        if let Some(ref before_day) = before {
            all.retain(|row| row.anchor_day.as_str() < before_day.as_str());
        }
        all.sort_by(|a, b| {
            b.started_at
                .cmp(&a.started_at)
                .then_with(|| b.id.cmp(&a.id))
        });
        let mut has_more = false;
        let mut next_before: Option<String> = None;
        if let Some(cap) = limit
            && all.len() > cap
        {
            // Keep complete day boundaries so `before={next_before}` never skips a sibling
            // Experience on the boundary day.
            let boundary_day = all[cap - 1].anchor_day.clone();
            let mut take_n = cap;
            while take_n < all.len() && all[take_n].anchor_day == boundary_day {
                take_n += 1;
            }
            if take_n < all.len() {
                has_more = true;
                next_before = Some(boundary_day);
                all.truncate(take_n);
            }
        }
        let hydrated = hydrate_experiences(&root, all);
        Json(json!({
            "from": from,
            "to": to,
            "before": before,
            "limit": limit,
            "has_more": has_more,
            "next_before": next_before,
            "facet": facet,
            "include_hidden": include_hidden,
            "hidden_count": hidden_count,
            "counts": counts,
            "facets": facet_summaries,
            "experiences": experience_views(&root, hydrated),
        }))
        .into_response()
    })
    .await
}

/// `GET /app/activities/api/experiences/stats/{month}?facet={slug}`
pub(super) async fn month_stats(
    State((root, _)): State<(PathBuf, Clock)>,
    RoutePath(month): RoutePath<String>,
    RawQuery(query): RawQuery,
) -> Response {
    if !crate::segments::is_month(&month) {
        return invalid(http::Detail::Raw(format!(
            "invalid month `{month}`: expected YYYYMM"
        )));
    }
    let facet = query_value(query.as_deref(), "facet").filter(|s| !s.is_empty());
    spawn_blocking_response(OwnerReadRole::ExperiencesMonthStats, move || {
        let facets = match facet {
            Some(f) => vec![f],
            None => match list_declared_facet_names(&root) {
                Ok(names) => names,
                Err(error) => return internal(error.to_string()),
            },
        };
        let year: i16 = month[0..4].parse().unwrap_or(2026);
        let mon: i8 = month[4..6].parse().unwrap_or(1);
        let last_day = jiff::civil::Date::new(year, mon, 1)
            .map(|d| d.days_in_month())
            .unwrap_or(28);
        let from = format!("{month}01");
        let to = format!("{month}{last_day:02}");
        let mut counts: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        for slug in &facets {
            match list_experiences_in_range(&root, slug, &from, &to, false) {
                Ok(rows) => {
                    for row in rows {
                        if !row.hidden && row.anchor_day.starts_with(&month) {
                            *counts.entry(row.anchor_day).or_insert(0) += 1;
                        }
                    }
                }
                Err(error) => return map_store_error(error),
            }
        }
        Json(counts).into_response()
    })
    .await
}

/// `GET /app/activities/api/day/{day}/experiences?facet={slug}&include_hidden=0|1`
pub(super) async fn list_day(
    State((root, _)): State<(PathBuf, Clock)>,
    RoutePath(day): RoutePath<String>,
    RawQuery(query): RawQuery,
) -> Response {
    if !is_day_key(&day) {
        return super::invalid_day_not_found();
    }
    let facet = query_value(query.as_deref(), "facet").filter(|s| !s.is_empty());
    let include_hidden = query_value(query.as_deref(), "include_hidden").as_deref() == Some("1");
    spawn_blocking_response(OwnerReadRole::ExperiencesDay, move || {
        let facets = match facet {
            Some(f) => vec![f],
            None => match list_declared_facet_names(&root) {
                Ok(names) => names,
                Err(error) => return internal(error.to_string()),
            },
        };
        let mut records = Vec::new();
        for f in facets {
            match load_experiences_overlapping_day(&root, &f, &day, include_hidden) {
                Ok(rows) => records.extend(rows),
                Err(error) => return map_store_error(error),
            }
        }
        let mut experiences = hydrate_experiences(&root, records);
        experiences.sort_by(|a, b| {
            a.experience
                .started_at
                .cmp(&b.experience.started_at)
                .then_with(|| a.experience.id.cmp(&b.experience.id))
        });
        Json(json!({
            "day": day,
            "experiences": experiences,
        }))
        .into_response()
    })
    .await
}

/// `GET /app/activities/api/day/{anchor_day}/experience/{exp_id}?facet={slug}&include_cross_facet_candidates=0|1`
pub(super) async fn detail(
    State((root, _)): State<(PathBuf, Clock)>,
    RoutePath((anchor_day, exp_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
) -> Response {
    if !is_day_key(&anchor_day) {
        return super::invalid_day_not_found();
    }
    spawn_blocking_response(OwnerReadRole::ExperiencesDetail, move || {
        let facet = match resolve_experience_facet(&root, query.as_deref(), &anchor_day, &exp_id) {
            Ok(f) => f,
            Err(resp) => return *resp,
        };
        let include_cross =
            query_value(query.as_deref(), "include_cross_facet_candidates").as_deref() == Some("1");
        match get_experience(&root, &facet, &anchor_day, &exp_id) {
            Ok(Some(exp)) => {
                let hydrated = hydrate_experience(&root, exp, Some(include_cross));
                Json(json!({ "experience": experience_view(&root, hydrated) })).into_response()
            }
            Ok(None) => not_found(exp_id),
            Err(error) => map_store_error(error),
        }
    })
    .await
}

#[derive(Deserialize)]
struct CreateExperienceRequest {
    primary_facet: String,
    activities: Vec<ActivityRef>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    locations: Option<Vec<String>>,
    #[serde(default)]
    note: Option<String>,
}

/// `POST /app/activities/api/experiences/create`
pub(super) async fn create(
    State((root, clock)): State<(PathBuf, Clock)>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let payload: CreateExperienceRequest = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(error) => return invalid(http::Detail::Raw(format!("invalid JSON body: {error}"))),
    };
    let primary_facet = payload.primary_facet.trim();
    if primary_facet.is_empty() {
        return invalid(http::Detail::Raw(
            "primary_facet must not be empty".to_owned(),
        ));
    }
    if payload.activities.is_empty() {
        return invalid(http::Detail::Raw(
            "activities must include at least one activity ref".to_owned(),
        ));
    }
    let actor = actor_from_headers(&headers);
    let now_iso = utc_z(clock.now().timestamp(), Precision::Secs);
    let initial_locations = payload.locations;
    let initial_note = payload.note;
    let mut activities = payload.activities;
    for act_ref in &mut activities {
        resolve_default_stream(&root, primary_facet, act_ref);
    }
    match create_owner_experience(
        &root,
        primary_facet,
        activities,
        payload.title,
        payload.summary,
        &actor,
        &now_iso,
    ) {
        Ok(mut record) => {
            if initial_locations.as_ref().is_some_and(|l| !l.is_empty()) {
                let patch = ExperienceDirectPatch {
                    title: None,
                    summary: None,
                    locations: initial_locations,
                    moments: None,
                    release_holds: Vec::new(),
                    note: initial_note,
                    expected_revision: None,
                };
                if let Ok(patched) = update_experience_direct(
                    &root,
                    &record.primary_facet,
                    &record.anchor_day,
                    &record.id,
                    patch,
                    &actor,
                    &now_iso,
                ) {
                    record = patched;
                }
            }
            let asked = solstone_core_system::owner_ask::ask_experience_compose(
                &root,
                &record.primary_facet,
                &record.anchor_day,
                &record.id,
                Some("owner_create"),
            )
            .is_ok();
            let hydrated = hydrate_experience(&root, record, Some(false));
            (
                StatusCode::CREATED,
                Json(json!({
                    "experience": experience_view(&root, hydrated),
                    "asked": asked,
                })),
            )
                .into_response()
        }
        Err(error) => map_store_error(error),
    }
}

#[derive(Deserialize)]
struct UpdateExperienceRequest {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    locations: Option<Vec<String>>,
    #[serde(default)]
    moments: Option<Vec<ExperienceMoment>>,
    #[serde(default)]
    release_holds: Vec<String>,
    #[serde(default)]
    clear_holds: Vec<String>,
    #[serde(default)]
    note: Option<String>,
    /// The `revision` of the experience the words were written over, 0 when it
    /// had none. With another one there now, nothing is saved.
    #[serde(default)]
    expected_revision: Option<u64>,
}

/// `POST /app/activities/api/day/{anchor_day}/experience/{exp_id}/update?facet={slug}`
pub(super) async fn update(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((anchor_day, exp_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !is_day_key(&anchor_day) {
        return super::invalid_day_not_found();
    }
    let facet = match resolve_experience_facet(&root, query.as_deref(), &anchor_day, &exp_id) {
        Ok(f) => f,
        Err(resp) => return *resp,
    };
    let payload: UpdateExperienceRequest = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(error) => return invalid(http::Detail::Raw(format!("invalid JSON body: {error}"))),
    };
    let mut combined_release_holds = payload.release_holds;
    for hold in payload.clear_holds {
        if !combined_release_holds.contains(&hold) {
            combined_release_holds.push(hold);
        }
    }
    let released_any = !combined_release_holds.is_empty();
    let patch = ExperienceDirectPatch {
        title: payload.title,
        summary: payload.summary,
        locations: payload.locations,
        moments: payload.moments,
        release_holds: combined_release_holds,
        note: payload.note,
        expected_revision: payload.expected_revision,
    };
    let actor = actor_from_headers(&headers);
    let now_iso = utc_z(clock.now().timestamp(), Precision::Secs);
    match update_experience_direct(&root, &facet, &anchor_day, &exp_id, patch, &actor, &now_iso) {
        Ok(record) => {
            let asked = if released_any {
                let ok = solstone_core_system::owner_ask::ask_experience_compose(
                    &root,
                    &record.primary_facet,
                    &record.anchor_day,
                    &record.id,
                    Some("owner_release_hold"),
                )
                .is_ok();
                if !ok {
                    solstone_core_facets::wake_experience_shares(&root);
                }
                ok
            } else {
                false
            };
            let hydrated = hydrate_experience(&root, record, Some(false));
            Json(json!({
                "experience": experience_view(&root, hydrated),
                "asked": asked,
            }))
            .into_response()
        }
        Err(error) => map_store_error(error),
    }
}

#[derive(Deserialize)]
struct MutateActivitiesRequest {
    #[serde(default)]
    add: Vec<ActivityRef>,
    #[serde(default)]
    remove: Vec<ActivityRef>,
    #[serde(default)]
    note: Option<String>,
}

/// `POST /app/activities/api/day/{anchor_day}/experience/{exp_id}/activities?facet={slug}`
pub(super) async fn mutate_activities(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((anchor_day, exp_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !is_day_key(&anchor_day) {
        return super::invalid_day_not_found();
    }
    let facet = match resolve_experience_facet(&root, query.as_deref(), &anchor_day, &exp_id) {
        Ok(f) => f,
        Err(resp) => return *resp,
    };
    let mut payload: MutateActivitiesRequest = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(error) => return invalid(http::Detail::Raw(format!("invalid JSON body: {error}"))),
    };
    if let Ok(Some(saved)) = get_experience(&root, &facet, &anchor_day, &exp_id) {
        for act in &mut payload.add {
            match_default_stream(&root, &saved, act, true);
        }
        for act in &mut payload.remove {
            match_default_stream(&root, &saved, act, false);
        }
    }
    let mutation = ExperienceActivitiesMutation {
        add: payload.add,
        remove: payload.remove,
        note: payload.note,
    };
    let actor = actor_from_headers(&headers);
    let now_iso = utc_z(clock.now().timestamp(), Precision::Secs);
    match mutate_experience_activities(
        &root,
        &facet,
        &anchor_day,
        &exp_id,
        mutation,
        &actor,
        &now_iso,
    ) {
        Ok(record) => {
            let asked = solstone_core_system::owner_ask::ask_experience_compose(
                &root,
                &record.primary_facet,
                &record.anchor_day,
                &record.id,
                Some("owner_activities"),
            )
            .is_ok();
            if !asked {
                solstone_core_facets::wake_experience_shares(&root);
            }
            let hydrated = hydrate_experience(&root, record, Some(false));
            Json(json!({
                "experience": experience_view(&root, hydrated),
                "asked": asked,
            }))
            .into_response()
        }
        Err(error) => map_store_error(error),
    }
}

#[derive(Default, Deserialize)]
struct MuteBody {
    #[serde(default)]
    note: Option<String>,
}

#[allow(clippy::too_many_arguments)]
async fn set_hidden(
    root: PathBuf,
    clock: Clock,
    anchor_day: String,
    exp_id: String,
    query: Option<String>,
    headers: HeaderMap,
    body: Bytes,
    hidden: bool,
) -> Response {
    if !is_day_key(&anchor_day) {
        return super::invalid_day_not_found();
    }
    let facet = match resolve_experience_facet(&root, query.as_deref(), &anchor_day, &exp_id) {
        Ok(f) => f,
        Err(resp) => return *resp,
    };
    let parsed: MuteBody = if body.is_empty() {
        MuteBody::default()
    } else {
        serde_json::from_slice(&body).unwrap_or_default()
    };
    let actor = actor_from_headers(&headers);
    let now_iso = utc_z(clock.now().timestamp(), Precision::Secs);
    match set_experience_hidden(
        &root,
        &facet,
        &anchor_day,
        &exp_id,
        hidden,
        &actor,
        parsed.note.as_deref(),
        &now_iso,
    ) {
        Ok(record) => {
            let hydrated = hydrate_experience(&root, record, None);
            Json(json!({ "experience": experience_view(&root, hydrated) })).into_response()
        }
        Err(error) => map_store_error(error),
    }
}

/// `POST /app/activities/api/day/{anchor_day}/experience/{exp_id}/mute?facet={slug}`
pub(super) async fn mute(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((anchor_day, exp_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    set_hidden(root, clock, anchor_day, exp_id, query, headers, body, true).await
}

/// `POST /app/activities/api/day/{anchor_day}/experience/{exp_id}/unmute?facet={slug}`
pub(super) async fn unmute(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((anchor_day, exp_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    set_hidden(root, clock, anchor_day, exp_id, query, headers, body, false).await
}

/// `GET /app/activities/api/day/{anchor_day}/experience/{exp_id}/share-preview?facet={slug}&tier=overview|moments|full`
pub(super) async fn share_preview(
    State((root, _)): State<(PathBuf, Clock)>,
    RoutePath((anchor_day, exp_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
) -> Response {
    if !is_day_key(&anchor_day) {
        return super::invalid_day_not_found();
    }
    spawn_blocking_response(OwnerReadRole::ExperiencesSharePreview, move || {
        let facet = match resolve_experience_facet(&root, query.as_deref(), &anchor_day, &exp_id) {
            Ok(f) => f,
            Err(resp) => return *resp,
        };
        let tier = match parse_share_tier(query_value(query.as_deref(), "tier").as_deref()) {
            Ok(t) => t,
            Err(resp) => return *resp,
        };
        match get_experience(&root, &facet, &anchor_day, &exp_id) {
            Ok(Some(exp)) => {
                let hydrated = hydrate_experience(&root, exp, None);
                let preview = project_experience_for_share(&hydrated, tier);
                Json(json!({ "preview": preview })).into_response()
            }
            Ok(None) => not_found(exp_id),
            Err(error) => map_store_error(error),
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use serde_json::Value;
    use solstone_core_facets::{append_activity_record, create_facet};
    use tempfile::TempDir;
    use tower::ServiceExt;

    async fn read_json(resp: Response) -> (StatusCode, Value) {
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .expect("body");
        let val = serde_json::from_slice(&bytes).expect("json");
        (status, val)
    }

    #[tokio::test]
    async fn headless_experience_api_full_lifecycle_and_share_preview() {
        let dir = TempDir::new().unwrap();
        create_facet(
            dir.path(),
            "personal",
            "Personal",
            "Personal",
            "#6366f1",
            "✨",
            None,
        )
        .unwrap();
        create_facet(dir.path(), "work", "Work", "Work", "#0ea5e9", "💼", None).unwrap();

        let mut act1 = serde_json::Map::new();
        act1.insert("id".to_owned(), json!("social_180000_600"));
        act1.insert("stream".to_owned(), json!("watch"));
        act1.insert("activity".to_owned(), json!("social"));
        act1.insert("description".to_owned(), json!("Dinner with Maya"));
        act1.insert("segments".to_owned(), json!(["180000_600"]));
        let _ = append_activity_record(dir.path(), "personal", "20260304", act1).unwrap();

        let mut act2 = serde_json::Map::new();
        act2.insert("id".to_owned(), json!("meeting_183000_600"));
        act2.insert("stream".to_owned(), json!("watch"));
        act2.insert("activity".to_owned(), json!("meeting"));
        act2.insert("description".to_owned(), json!("Quick check-in"));
        act2.insert("segments".to_owned(), json!(["183000_600"]));
        let _ = append_activity_record(dir.path(), "work", "20260304", act2).unwrap();

        let app = super::super::routes(dir.path().to_path_buf(), Clock::owner(dir.path()));

        // 1. Create
        let (status, created) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/app/activities/api/experiences/create")
                        .header("content-type", "application/json")
                        .header(ACTOR_HEADER, ACTOR_OWNER)
                        .body(Body::from(
                            json!({
                                "primary_facet": "personal",
                                "activities": [{"day": "20260304", "stream": "watch", "id": "social_180000_600"}],
                                "title": "Evening dinner",
                                "summary": "Alex met Maya for dinner."
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(created["asked"], true);
        let exp_id = created["experience"]["id"].as_str().unwrap().to_owned();

        // 2. List day
        let (status, listed) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/app/activities/api/day/20260304/experiences?facet=personal")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(listed["experiences"].as_array().unwrap().len(), 1);
        assert_eq!(
            listed["experiences"][0]["hydrated"]["activities"][0]["segment_evidence"][0]["transcript_url"],
            "/app/memories/20260304?stream=watch#180000_600"
        );
        assert!(listed["experiences"][0]["available_media"].is_array());

        // 2b. Multi-day stream & per-day counts
        let (status, stream_resp) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/app/activities/api/experiences?facet=personal&before=20260310&limit=10")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(stream_resp["experiences"].as_array().unwrap().len(), 1);
        assert_eq!(stream_resp["counts"]["20260304"], 1);
        assert_eq!(stream_resp["has_more"], false);

        // 2c. Month stats (including 28-day February safety)
        let (status, march_stats) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/app/activities/api/experiences/stats/202603?facet=personal")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(march_stats["20260304"], 1);
        let (status, feb_stats) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/app/activities/api/experiences/stats/202602?facet=personal")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(feb_stats, json!({}));

        // 3. Detail with cross-facet nearby candidates
        let (status, det) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri(format!(
                            "/app/activities/api/day/20260304/experience/{exp_id}?facet=personal&include_cross_facet_candidates=1"
                        ))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            det["experience"]["nearby_candidates"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["ref"]["id"] == "meeting_183000_600")
        );

        // 4. Add cross-facet activity (B1 explicit owner add)
        let (status, added) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(format!(
                            "/app/activities/api/day/20260304/experience/{exp_id}/activities?facet=personal"
                        ))
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "add": [{"day": "20260304", "stream": "watch", "id": "meeting_183000_600", "facet": "work"}]
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            added["experience"]["activities"].as_array().unwrap().len(),
            2
        );

        // 5. Direct update title + moments
        let (status, updated) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(format!(
                            "/app/activities/api/day/20260304/experience/{exp_id}/update?facet=personal"
                        ))
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "title": "Dinner and check-in",
                                "moments": [{
                                    "id": "m1",
                                    "started_at": "2026-03-04 18:00",
                                    "ended_at": "2026-03-04 18:40",
                                    "summary": "Alex had dinner and checked in.",
                                    "activity_refs": [{"day": "20260304", "stream": "watch", "id": "social_180000_600"}],
                                    "segment_refs": ["20260304/watch/180000_600"],
                                    "media_refs": []
                                }]
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated["experience"]["owner_holds"]["title"], true);

        // 5b. Clear holds (`clear_holds`) -> releases holds & enqueues OwnerAsk experience_compose
        let (status, cleared) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(format!(
                            "/app/activities/api/day/20260304/experience/{exp_id}/update?facet=personal"
                        ))
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "clear_holds": ["title", "moment:m1"]
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(cleared["asked"], true);
        assert_eq!(cleared["experience"]["owner_holds"]["title"], false);
        assert!(
            cleared["experience"]["owner_holds"]["moment_ids"]
                .as_array()
                .unwrap()
                .is_empty()
        );

        // 5c. Day activities view exposes experience membership back-pointers cleanly
        //     (including cross-facet constituent activity in `work`).
        let (status, day_view) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/app/activities/api/day/20260304/view")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let view_items = day_view["items"].as_array().unwrap();
        for expected_id in ["social_180000_600", "meeting_183000_600"] {
            let act_item = view_items
                .iter()
                .find(|it| it["id"] == expected_id)
                .expect("activity present in day view");
            let backrefs = act_item["experiences"]
                .as_array()
                .expect("experience back-pointer attached");
            assert_eq!(backrefs.len(), 1);
            assert_eq!(backrefs[0]["id"], exp_id);
            assert_eq!(backrefs[0]["primary_facet"], "personal");
            assert_eq!(backrefs[0]["anchor_day"], "20260304");
        }

        // 6. Share preview tiers
        let (status, preview_ov) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri(format!(
                            "/app/activities/api/day/20260304/experience/{exp_id}/share-preview?facet=personal&tier=overview"
                        ))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(preview_ov["preview"]["policy"], "overview_only");
        assert!(preview_ov["preview"].get("moments").is_none());

        let (status, preview_full) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri(format!(
                            "/app/activities/api/day/20260304/experience/{exp_id}/share-preview?facet=personal&tier=full"
                        ))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(preview_full["preview"]["policy"], "full_hydrated_detail");
        assert_eq!(
            preview_full["preview"]["moments"].as_array().unwrap().len(),
            1
        );

        // 7. Mute & Unmute
        let (status, muted) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(format!(
                            "/app/activities/api/day/20260304/experience/{exp_id}/mute?facet=personal"
                        ))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(muted["experience"]["hidden"], true);

        let (status, listed_after_mute) = read_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri("/app/activities/api/day/20260304/experiences?facet=personal")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            listed_after_mute["experiences"]
                .as_array()
                .unwrap()
                .is_empty()
        );

        let (status, unmuted) = read_json(
            app.oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!(
                        "/app/activities/api/day/20260304/experience/{exp_id}/unmute?facet=personal"
                    ))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(unmuted["experience"]["hidden"], false);

        // Year sentinel bounds ("20260000".."20269999") used by /app/year/api/view must count 20260304.
        let year_counts = experience_day_counts_between(dir.path(), "20260000", "20269999");
        assert_eq!(year_counts.get("20260304"), Some(&1));
    }

    #[test]
    fn facet_summary_json_from_none_preserves_fallback_fields() {
        let val = facet_summary_json_from("fallback_slug", None, 7);
        assert_eq!(
            val,
            json!({
                "name": "fallback_slug",
                "count": 7,
                "title": "fallback_slug",
                "color": "",
                "emoji": "",
                "icon": "",
                "icon_svg": Value::Null,
                "muted": false,
            })
        );
    }

    #[tokio::test]
    async fn single_read_facet_declarations_preserve_muted_minimal_and_malformed_behavior() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();

        // Unmuted facet with an experience.
        create_facet(root, "open", "Open", "Open", "#22c55e", "o", None).unwrap();
        // Muted facet with an experience (create experience first, then mute the facet).
        create_facet(root, "quiet", "Quiet", "Quiet", "#64748b", "q", None).unwrap();

        // Minimal `{}` facet.json.
        std::fs::create_dir_all(root.join("facets/minimal")).unwrap();
        std::fs::write(root.join("facets/minimal/facet.json"), "{}").unwrap();

        // Malformed facet.json dir (must remain omitted from declared list).
        std::fs::create_dir_all(root.join("facets/broken")).unwrap();
        std::fs::write(root.join("facets/broken/facet.json"), "{not json").unwrap();

        for (slug, act_id) in [("open", "act_open"), ("quiet", "act_quiet")] {
            let mut act = serde_json::Map::new();
            act.insert("id".to_owned(), json!(act_id));
            act.insert("stream".to_owned(), json!("watch"));
            act.insert("activity".to_owned(), json!("social"));
            act.insert("description".to_owned(), json!("Activity"));
            act.insert("segments".to_owned(), json!(["100000_300"]));
            let _ = append_activity_record(root, slug, "20260304", act).unwrap();
            let _ = create_owner_experience(
                root,
                slug,
                vec![ActivityRef {
                    day: "20260304".to_owned(),
                    stream: "watch".to_owned(),
                    id: act_id.to_owned(),
                    facet: None,
                }],
                Some(format!("{slug} title")),
                None,
                "owner",
                "2026-03-04T12:00:00Z",
            )
            .unwrap();
        }

        let quiet_decl = root.join("facets/quiet/facet.json");
        let mut quiet_val: Value =
            serde_json::from_slice(&std::fs::read(&quiet_decl).unwrap()).unwrap();
        quiet_val["muted"] = json!(true);
        std::fs::write(&quiet_decl, serde_json::to_vec(&quiet_val).unwrap()).unwrap();

        let app = super::super::routes(root.to_path_buf(), Clock::owner(root));

        // Default list_range and index exclude muted facet from counts/experiences,
        // include unmuted + minimal + muted in `facets` summary, and omit malformed `broken`.
        for uri in [
            "/app/activities/api/experiences",
            "/app/experiences/api/index",
        ] {
            let (status, body) = read_json(
                app.clone()
                    .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                    .await
                    .unwrap(),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            assert_eq!(body["counts"]["20260304"], 1, "{uri}");
            let facets = body["facets"].as_array().unwrap();
            let names: Vec<&str> = facets.iter().filter_map(|f| f["name"].as_str()).collect();
            assert!(names.contains(&"open"), "{uri}: {names:?}");
            assert!(names.contains(&"quiet"), "{uri}: {names:?}");
            assert!(names.contains(&"minimal"), "{uri}: {names:?}");
            assert!(!names.contains(&"broken"), "{uri}: {names:?}");
            let minimal = facets.iter().find(|f| f["name"] == "minimal").unwrap();
            assert_eq!(minimal["title"], "minimal");
            assert_eq!(minimal["muted"], false);
            let quiet = facets.iter().find(|f| f["name"] == "quiet").unwrap();
            assert_eq!(quiet["muted"], true);
            assert_eq!(quiet["count"], 1);
            if uri.ends_with("experiences") {
                assert_eq!(body["experiences"].as_array().unwrap().len(), 1);
                assert_eq!(body["experiences"][0]["primary_facet"], "open");
            }
        }

        // Explicit `?facet=quiet` includes the muted facet's experience and counts.
        for uri in [
            "/app/activities/api/experiences?facet=quiet",
            "/app/experiences/api/index?facet=quiet",
        ] {
            let (status, body) = read_json(
                app.clone()
                    .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                    .await
                    .unwrap(),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            assert_eq!(body["counts"]["20260304"], 1, "{uri}");
            if uri.contains("experiences?facet") {
                assert_eq!(body["experiences"].as_array().unwrap().len(), 1);
                assert_eq!(body["experiences"][0]["primary_facet"], "quiet");
            }
        }
    }

    #[tokio::test]
    async fn create_leaves_a_default_stream_out_only_when_one_activity_can_be_meant() {
        const PLAIN: &str = r#"{"id":"a","title":"Dinner"}"#;
        for (rows, stream, missing) in [
            (PLAIN.to_owned(), "", false),
            (
                format!("{PLAIN}\n{{\"id\":\"a\",\"stream\":\"watch\"}}"),
                "default",
                true,
            ),
            (format!("{PLAIN}\n{{\"id\":"), "default", true),
        ] {
            let dir = TempDir::new().unwrap();
            create_facet(dir.path(), "personal", "Personal", "", "#6366f1", "", None).unwrap();
            let folder = dir.path().join("facets/personal/activities");
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("20260304.jsonl"), &rows).unwrap();
            let app = super::super::routes(dir.path().to_path_buf(), Clock::owner(dir.path()));
            let body = json!({
                "primary_facet": "personal",
                "activities": [{"day": "20260304", "stream": "default", "id": "a"}],
            });
            let (status, created) =
                call(&app, "POST", "/app/activities/api/experiences/create", body).await;
            assert_eq!(status, StatusCode::CREATED, "{created}");
            let made = &created["experience"];
            assert_eq!(made["activities"][0]["stream"], stream, "{rows}");
            let found = &made["hydrated"]["activities"][0];
            assert_eq!(
                found["missing"].as_bool().unwrap_or(false),
                missing,
                "{rows}"
            );
        }
    }

    #[tokio::test]
    async fn an_activity_with_no_stream_is_added_and_removed_by_the_name_that_made_it() {
        let dir = TempDir::new().unwrap();
        create_facet(dir.path(), "garden", "Garden", "", "#6366f1", "", None).unwrap();
        // The walk was recorded straight into the day's folder, which readers call `_default`.
        std::fs::create_dir_all(dir.path().join("chronicle/20260304/180000_600")).unwrap();
        for (id, segments) in [("dinner", json!([])), ("walk", json!(["180000_600"]))] {
            let row = json!({"id": id, "activity": "social", "title": id, "segments": segments});
            let row = row.as_object().unwrap().clone();
            let _ = append_activity_record(dir.path(), "garden", "20260304", row).unwrap();
        }
        let app = super::super::routes(dir.path().to_path_buf(), Clock::owner(dir.path()));
        let named = |id: &str| json!({"day": "20260304", "stream": "default", "id": id});
        let body = json!({
            "primary_facet": "garden",
            "activities": [named("dinner"), named("walk")],
        });
        let (status, created) =
            call(&app, "POST", "/app/activities/api/experiences/create", body).await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        let id = created["experience"]["id"].as_str().unwrap();
        let uri =
            format!("/app/activities/api/day/20260304/experience/{id}/activities?facet=garden");
        let held = |shown: &Value| {
            let held = shown["experience"]["hydrated"]["activities"].as_array();
            let mut held = held
                .unwrap()
                .iter()
                .inspect(|act| assert_ne!(act["missing"], true, "{shown}"))
                .map(|act| act["title"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>();
            held.sort();
            held
        };
        for (act, other) in [("dinner", "walk"), ("walk", "dinner")] {
            for (change, left) in [
                (json!({"remove": [named(act)]}), vec![other]),
                (json!({"add": [named(act)]}), vec!["dinner", "walk"]),
                // One that is there already isn't added twice.
                (json!({"add": [named(act)]}), vec!["dinner", "walk"]),
            ] {
                let (status, shown) = call(&app, "POST", &uri, change.clone()).await;
                assert_eq!(status, StatusCode::OK, "{change}: {shown}");
                assert_eq!(held(&shown), left, "{change}");
            }
        }
    }

    #[tokio::test]
    async fn a_preview_takes_every_name_of_a_level_of_detail_and_no_other() {
        let dir = TempDir::new().unwrap();
        let (app, made) = grouped(&dir, json!({"summary": "A story."})).await;
        let id = made["id"].as_str().unwrap();
        for (tier, expected) in [
            ("overview", StatusCode::OK),
            ("moments", StatusCode::OK),
            ("full", StatusCode::OK),
            ("full_hydrated", StatusCode::OK),
            ("everything", StatusCode::BAD_REQUEST),
        ] {
            let uri = format!(
                "/app/activities/api/day/20260304/experience/{id}/share-preview?facet=personal&tier={tier}"
            );
            let (status, body) = call(&app, "GET", &uri, json!({})).await;
            assert_eq!(status, expected, "{tier}: {body}");
        }
    }

    /// A journal with one activity, `Quokkas`, grouped into an Experience by its
    /// owner. Returns the Experience as the page reads it.
    async fn grouped(dir: &TempDir, words: Value) -> (axum::Router, Value) {
        create_facet(dir.path(), "personal", "Personal", "", "#6366f1", "", None).unwrap();
        // Search leaves out an activity whose recording isn't in the journal.
        let recording = dir.path().join("chronicle/20260304/watch/180000_600");
        std::fs::create_dir_all(recording).unwrap();
        let Value::Object(activity) = json!({
            "id": "social_180000_600", "stream": "watch", "activity": "social",
            "description": "Quokkas", "segments": ["180000_600"],
        }) else {
            unreachable!()
        };
        let _ = append_activity_record(dir.path(), "personal", "20260304", activity).unwrap();
        let app = super::super::routes(dir.path().to_path_buf(), Clock::owner(dir.path()));
        let mut body = json!({
            "primary_facet": "personal",
            "activities": [{"day": "20260304", "stream": "watch", "id": "social_180000_600"}],
        });
        body.as_object_mut()
            .unwrap()
            .extend(words.as_object().unwrap().clone());
        let (status, created) =
            call(&app, "POST", "/app/activities/api/experiences/create", body).await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        (app, created["experience"].clone())
    }

    async fn call(app: &axum::Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .header(ACTOR_HEADER, ACTOR_OWNER)
            .body(Body::from(body.to_string()))
            .unwrap();
        read_json(app.clone().oneshot(request).await.unwrap()).await
    }

    fn choose_an_engine(root: &Path) {
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"local"}}}"#,
        )
        .unwrap();
    }

    /// `story_pending` in the list and in the Experience's own read.
    async fn pending(app: &axum::Router, id: &str) -> (Value, Value) {
        let (_, list) = call(app, "GET", "/app/activities/api/experiences", json!({})).await;
        let (_, one) = call(
            app,
            "GET",
            &format!("/app/activities/api/day/20260304/experience/{id}?facet=personal"),
            json!({}),
        )
        .await;
        (
            list["experiences"][0]["story_pending"].clone(),
            one["experience"]["story_pending"].clone(),
        )
    }

    #[tokio::test]
    async fn a_story_is_pending_only_while_an_ask_still_owes_it() {
        let dir = TempDir::new().unwrap();
        choose_an_engine(dir.path());
        let (app, created) = grouped(&dir, json!({})).await;
        let id = created["id"].as_str().unwrap().to_owned();
        let yes = (json!(true), json!(true));
        let no = (json!(false), json!(false));
        assert_eq!(created["story_pending"], true, "the page shows this answer");
        assert_eq!(pending(&app, &id).await, yes);

        // With no engine to write it, the ask waits for good.
        std::fs::remove_file(dir.path().join("config/journal.json")).unwrap();
        assert_eq!(pending(&app, &id).await, no);
        choose_an_engine(dir.path());
        assert_eq!(pending(&app, &id).await, yes);

        // Nothing is asked for.
        let asks = dir.path().join("health/owner-asks.json");
        let saved = std::fs::read(&asks).unwrap();
        std::fs::remove_file(&asks).unwrap();
        assert_eq!(pending(&app, &id).await, no);
        std::fs::write(&asks, "{ damaged").unwrap();
        assert_eq!(pending(&app, &id).await, no);
        std::fs::write(&asks, saved).unwrap();
        assert_eq!(pending(&app, &id).await, yes);

        // One with words has its story, whatever is asked for.
        let update =
            format!("/app/activities/api/day/20260304/experience/{id}/update?facet=personal");
        call(&app, "POST", &update, json!({"summary": "A story."})).await;
        assert_eq!(pending(&app, &id).await, no);
    }

    #[tokio::test]
    async fn an_activity_shows_its_experience_whichever_way_the_stream_is_written() {
        let dir = TempDir::new().unwrap();
        let (app, created) = grouped(&dir, json!({"title": "Dinner"})).await;
        // A recording of the default stream, which its activity's row leaves out. Without
        // one, a row that names no stream has none.
        let recording = dir.path().join("chronicle/20260304/180000_600");
        let facet = dir.path().join("facets/personal");
        let rewrite = |file: &str, change: &dyn Fn(&mut Value)| {
            let path = facet.join(file).join("20260304.jsonl");
            let text = std::fs::read_to_string(&path).unwrap();
            let mut row: Value = serde_json::from_str(text.trim()).unwrap();
            change(&mut row);
            std::fs::write(&path, format!("{row}\n")).unwrap();
        };
        // `none`, `live` or `removed`: what there is of the recording.
        for (recorded, row, meant, shown) in [
            ("none", None, "", true),
            ("none", None, "_default", false),
            ("live", None, "_default", true),
            ("live", None, "", true),
            ("live", None, "phone", false),
            ("live", Some("watch"), "watch", true),
            ("live", Some("watch"), "", true),
            ("live", Some("watch"), "_default", false),
            ("live", Some("watch"), "phone", false),
            ("removed", None, "_default", true),
        ] {
            if recorded != "none" {
                std::fs::create_dir_all(&recording).unwrap();
            }
            if recorded == "removed" {
                std::fs::write(recording.join("tombstone.json"), "{}").unwrap();
            }
            rewrite("activities", &|record| {
                let record = record.as_object_mut().unwrap();
                record.remove("stream");
                if let Some(stream) = row {
                    record.insert("stream".to_owned(), json!(stream));
                }
            });
            rewrite("experiences", &|record| {
                record["activities"][0]["stream"] = json!(meant);
            });
            let (status, view) = call(
                &app,
                "GET",
                "/app/activities/api/day/20260304/view",
                json!({}),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let item = &view["items"][0];
            assert_eq!(item["id"], "social_180000_600", "{view}");
            let ids: Vec<&Value> = item["experiences"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|exp| &exp["id"])
                .collect();
            let wanted = if shown { vec![&created["id"]] } else { vec![] };
            let label = format!("{recorded} {row:?} for {meant:?}");
            assert_eq!(ids, wanted, "{label}");

            // A link that names a stream finds it by the one these two reads give, or not
            // at all, just as the experience itself does.
            let stream = &item["effective_stream"];
            assert_eq!(meant.is_empty() || stream == meant, shown, "{label}");
            let (_, one) = call(
                &app,
                "GET",
                "/app/activities/api/day/20260304/record/social_180000_600?facet=personal",
                json!({}),
            )
            .await;
            assert_eq!(&one["effective_stream"], stream, "{label}");
            let uri = format!(
                "/app/activities/api/day/20260304/experience/{}?facet=personal",
                created["id"].as_str().unwrap()
            );
            let (_, seen) = call(&app, "GET", &uri, json!({})).await;
            let of = &seen["experience"]["hydrated"]["activities"][0];
            let sources = &seen["experience"]["activity_sources"];
            if recorded == "none" && meant.is_empty() {
                // Only the watch has this segment. Once the default recording
                // also exists, the source is ambiguous.
                assert_eq!(sources, &json!({"0": "watch"}));
                assert_eq!(of["ref"]["stream"], "");
                assert_eq!(of["segment_evidence"][0]["stream"], "");
            } else {
                assert!(sources.is_null(), "{label}: {sources}");
            }
            assert_eq!(
                of["missing"],
                json!(!shown || recorded == "removed"),
                "{label}: {seen}"
            );
        }

        // Two experiences over it, one that names the default stream and one that names
        // none: it shows both.
        rewrite("activities", &|record| {
            record.as_object_mut().unwrap().remove("stream");
        });
        let path = facet.join("experiences/20260304.jsonl");
        let first: Value =
            serde_json::from_str(std::fs::read_to_string(&path).unwrap().trim()).unwrap();
        let over = |id: &str, stream: &str| {
            let mut exp = first.clone();
            exp["id"] = json!(id);
            exp["activities"][0]["stream"] = json!(stream);
            format!("{exp}\n")
        };
        let both = over("exp_named", "_default") + &over("exp_unnamed", "");
        std::fs::write(&path, both).unwrap();
        let uri = "/app/activities/api/day/20260304/view";
        let (_, view) = call(&app, "GET", uri, json!({})).await;
        let ids: Vec<&Value> = view["items"][0]["experiences"]
            .as_array()
            .unwrap()
            .iter()
            .map(|exp| &exp["id"])
            .collect();
        assert_eq!(ids, ["exp_named", "exp_unnamed"], "{view}");
    }

    #[tokio::test]
    async fn a_save_over_another_version_is_refused_and_changes_nothing() {
        let dir = TempDir::new().unwrap();
        let (app, created) = grouped(&dir, json!({"title": "Walk"})).await;
        let id = created["id"].as_str().unwrap();
        let url = format!("/app/activities/api/day/20260304/experience/{id}/update?facet=personal");
        // As the page has it: one that was never changed gives no number.
        let read = created["revision"].as_u64().unwrap_or(0);
        let mine = json!({"title": "Mine", "expected_revision": read});
        let (status, saved) = call(&app, "POST", &url, mine).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(saved["experience"]["revision"], read + 1);

        let file = dir
            .path()
            .join("facets/personal/experiences/20260304.jsonl");
        let before = std::fs::read(&file).unwrap();
        let old = json!({"title": "Old", "expected_revision": read});
        let (status, refused) = call(&app, "POST", &url, old).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(refused["reason_code"], "experience_changed");
        assert_eq!(std::fs::read(&file).unwrap(), before);

        let (status, saved) = call(&app, "POST", &url, json!({"title": "Any"})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(saved["experience"]["title"], "Any");
    }

    #[tokio::test]
    async fn hiding_an_experience_keeps_its_activities_in_search() {
        let dir = TempDir::new().unwrap();
        let (app, created) = grouped(&dir, json!({"summary": "Zebrafinch"})).await;
        let found = |word: &str| {
            solstone_core_indexer_store::scan::scan_journal(dir.path(), true).unwrap();
            solstone_core_indexer_store::open_index_reader(dir.path())
                .unwrap()
                .query_row(
                    "SELECT COUNT(*) FROM chunks WHERE chunks MATCH ? AND path LIKE 'facets/%'",
                    [word],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap()
                > 0
        };
        assert!(found("Zebrafinch") && found("Quokkas"));
        let id = created["id"].as_str().unwrap();
        let mute = format!("/app/activities/api/day/20260304/experience/{id}/mute?facet=personal");
        let (status, hidden) = call(&app, "POST", &mute, json!({})).await;
        assert_eq!(status, StatusCode::OK);
        // What the page tells the owner rests on both.
        assert_eq!(
            hidden["experience"]["hydrated"]["activities"][0]["hidden"],
            false
        );
        assert!(!found("Zebrafinch"));
        assert!(found("Quokkas"));
    }
}
