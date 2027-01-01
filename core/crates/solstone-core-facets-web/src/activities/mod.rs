// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native activities API routes.

use std::path::{Path, PathBuf};

use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path as RoutePath, RawQuery, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde_json::{Map, Value, json};
use solstone_core_entity::EntityResolutionEntity;
use solstone_core_facets::{
    ActivityRecord, AppendOutcome, activity_value_or_empty, activity_value_string,
    read_detected_entities,
};
use solstone_core_format::content::{Family, produce_chunks_by_shape};
use solstone_core_journal_io::is_day_key;
use solstone_core_time::{Precision, day_key, utc_z};

use crate::{Clock, http};

mod experiences;
mod lines;
mod view;

pub(crate) fn activity_day_counts(
    root: &std::path::Path,
) -> std::collections::BTreeMap<String, usize> {
    view::compute_day_counts(root, None)
}

pub(crate) fn activity_day_counts_between(
    root: &std::path::Path,
    from: &str,
    to: &str,
) -> std::collections::BTreeMap<String, usize> {
    view::compute_day_counts_between(root, None, from, to)
}

pub(crate) fn activity_years(
    root: &std::path::Path,
    through: &str,
) -> std::collections::BTreeSet<String> {
    view::day_count_years(root, None, through)
}

pub(crate) fn experience_day_counts(
    root: &std::path::Path,
) -> std::collections::BTreeMap<String, usize> {
    experiences::experience_day_counts(root)
}

pub(crate) fn experience_day_counts_between(
    root: &std::path::Path,
    from: &str,
    to: &str,
) -> std::collections::BTreeMap<String, usize> {
    experiences::experience_day_counts_between(root, from, to)
}

pub(crate) fn experience_years(
    root: &std::path::Path,
    through: &str,
) -> std::collections::BTreeSet<String> {
    experiences::experience_years(root, through)
}

pub(crate) const ACTOR_HEADER: &str = "x-solstone-actor";
pub(crate) const ACTOR_OWNER: &str = "owner";

pub fn routes(root: PathBuf, clock: Clock) -> Router {
    Router::new()
        .route("/app/activities/workspace", get(activities_workspace_route))
        .route("/app/activities/", get(activities_today_redirect))
        .route("/app/activities/{day}", get(activities_day_shell))
        .route(
            "/app/experiences/workspace",
            get(experiences_workspace_route),
        )
        .route("/app/experiences/", get(experiences_shell_route))
        .route("/app/experiences/{day}", get(experiences_day_shell))
        .route("/app/experiences/api/index", get(experiences::index))
        .route("/app/activities/api/day/{day}/view", get(day_view))
        .route("/app/activities/api/index", get(activities_index))
        .route("/app/activities/api/stats/{month}", get(activities_stats))
        .route(
            "/app/activities/api/day/{day}/records",
            get(list).post(create),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}",
            get(record),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/update",
            post(update),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/edits/remove",
            post(remove_edit),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/lines",
            post(lines::set_lines),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/mute",
            post(mute),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/unmute",
            post(unmute),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/separate",
            post(separate),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/media/remove",
            post(media_remove),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/media/restore",
            post(media_restore),
        )
        .route(
            "/app/activities/api/day/{day}/record/{span_id}/media/move",
            post(media_move),
        )
        .route(
            "/app/activities/api/experiences",
            get(experiences::list_range),
        )
        .route(
            "/app/activities/api/experiences/stats/{month}",
            get(experiences::month_stats),
        )
        .route(
            "/app/activities/api/day/{day}/experiences",
            get(experiences::list_day),
        )
        .route(
            "/app/activities/api/day/{anchor_day}/experience/{exp_id}",
            get(experiences::detail),
        )
        .route(
            "/app/activities/api/experiences/create",
            post(experiences::create),
        )
        .route(
            "/app/activities/api/day/{anchor_day}/experience/{exp_id}/update",
            post(experiences::update),
        )
        .route(
            "/app/activities/api/day/{anchor_day}/experience/{exp_id}/activities",
            post(experiences::mutate_activities),
        )
        .route(
            "/app/activities/api/day/{anchor_day}/experience/{exp_id}/mute",
            post(experiences::mute),
        )
        .route(
            "/app/activities/api/day/{anchor_day}/experience/{exp_id}/unmute",
            post(experiences::unmute),
        )
        .route(
            "/app/activities/api/day/{anchor_day}/experience/{exp_id}/share-preview",
            get(experiences::share_preview),
        )
        .with_state((root, clock))
}

async fn activities_workspace_route() -> Response {
    crate::assets::activities_workspace()
}

// The shell fetches this fragment and fills in its copy before mounting it.
// Opened as a page, it would show the copy's catalog ids, so a browser
// navigation goes to the experiences page instead. The redirect is temporary:
// a remembered permanent one would also redirect the shell's own fetch.
async fn experiences_workspace_route(headers: HeaderMap) -> Response {
    if headers
        .get("sec-fetch-mode")
        .is_some_and(|mode| mode == "navigate")
    {
        return Redirect::to("/app/experiences/").into_response();
    }
    crate::assets::experiences_workspace()
}

async fn experiences_shell_route() -> Response {
    crate::assets::shell()
}

async fn experiences_day_shell(RoutePath(day): RoutePath<String>) -> Response {
    if is_day_key(&day) {
        crate::assets::shell()
    } else {
        invalid_day_not_found()
    }
}

fn today(clock: &Clock) -> String {
    day_key(clock.now().date())
}

async fn activities_today_redirect(
    State((_, clock)): State<(PathBuf, Clock)>,
    RawQuery(query): RawQuery,
) -> Response {
    let day = today(&clock);
    let location = match query {
        Some(q) if !q.is_empty() => format!("/app/activities/{day}?{q}"),
        _ => format!("/app/activities/{day}"),
    };
    Response::builder()
        .status(StatusCode::FOUND)
        .header(axum::http::header::LOCATION, location)
        .body(axum::body::Body::empty())
        .expect("redirect response builds")
        .into_response()
}

async fn activities_day_shell(RoutePath(day): RoutePath<String>) -> Response {
    if is_day_key(&day) {
        crate::assets::shell()
    } else {
        invalid_day_not_found()
    }
}

fn invalid_day_not_found() -> Response {
    http::error(
        "invalid_day",
        "journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used",
        http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.day.not.found",
        ),
        StatusCode::NOT_FOUND,
    )
}

async fn list(
    State((root, _)): State<(PathBuf, Clock)>,
    RoutePath(day): RoutePath<String>,
    RawQuery(query): RawQuery,
) -> Response {
    let facet = query_value(query.as_deref(), "facet").filter(|facet| !facet.is_empty());
    let include_hidden = query_value(query.as_deref(), "include_hidden").as_deref() == Some("1");
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::ActivitiesDayRecords,
        move || {
            let facets = match facet {
                Some(facet) => vec![facet],
                None => match solstone_core_facets::list_declared_facet_names(&root) {
                    Ok(names) => names,
                    Err(error) => return internal(error.to_string()),
                },
            };
            let mut items = Vec::new();
            for facet in facets {
                match solstone_core_facets::load_activity_records(
                    &root,
                    &facet,
                    &day,
                    include_hidden,
                ) {
                    Ok(records) => items.extend(records.into_iter().map(|mut record| {
                        record.insert("facet".to_owned(), Value::String(facet.clone()));
                        record.insert("day".to_owned(), Value::String(day.clone()));
                        payload(record)
                    })),
                    Err(error) => return internal(error.to_string()),
                }
            }
            Json(json!({"items":items})).into_response()
        },
    )
    .await
}

async fn record(
    State((root, _)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
) -> Response {
    let facet = query_value(query.as_deref(), "facet").unwrap_or_default();
    if facet.is_empty() {
        return not_found(span_id);
    }
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::ActivitiesRecordDetail,
        // Read as the day view reads it: a line that isn't text costs only itself.
        move || match solstone_core_facets::load_activity_records_readable(
            &root, &facet, &day, true,
        )
        .map(|rows| rows.into_iter().find(|row| string(row, "id") == span_id))
        {
            Ok(Some(value)) => {
                let mut cache = solstone_core_facets::ActivityMediaCache::new();
                let (media, removed_media) =
                    solstone_core_facets::hydrate_activity_media_cached(&root, &value, &mut cache);
                // As in the day view: the stream it is in, empty when the journal can't tell.
                let known = solstone_core_system::activity_state::effective_activity_stream(
                    &root, &day, &value,
                )
                .unwrap_or_default()
                .to_owned();
                let own_media = solstone_core_facets::activity_own_picture(&root, &day, &value);
                let mut body = payload(value);
                if let Some(obj) = body.as_object_mut() {
                    obj.insert("effective_stream".to_owned(), json!(known));
                    if let Some(own_media) = own_media {
                        obj.insert("own_media".to_owned(), json!(own_media));
                    }
                    if !media.is_empty() {
                        obj.insert("media".to_owned(), json!(media));
                    }
                    if !removed_media.is_empty() {
                        obj.insert("removed_media".to_owned(), json!(removed_media));
                    }
                }
                Json(body).into_response()
            }
            Ok(None)
            | Err(solstone_core_facets::ActivityRecordStoreError::MissingDayFile { .. }) => {
                not_found(span_id)
            }
            Err(error) => internal(error.to_string()),
        },
    )
    .await
}

async fn create(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath(day): RoutePath<String>,
    RawQuery(query): RawQuery,
    body: Bytes,
) -> Response {
    let body = object_body(&body);
    let title = string(&body, "title").trim().to_owned();
    let source = body
        .get("source")
        .map(|value| activity_value_or_empty(Some(value)))
        .filter(|source| !source.is_empty())
        .unwrap_or_else(|| "user".to_owned());
    if title.is_empty() {
        return invalid(http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.title.must.not.be.empty",
        ));
    }
    if source != "user" {
        return invalid(http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.source.must.be.user",
        ));
    }
    // The journal holds what has happened: an activity can't be on a day that
    // has begun nowhere yet. Anywhere, so no time zone refuses a real today.
    let today_anywhere = day_key(
        jiff::tz::Offset::UTC
            .to_datetime(clock.now().timestamp() + jiff::SignedDuration::from_hours(14))
            .date(),
    );
    if day > today_anywhere {
        return invalid(http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.day.must.not.be.after.today",
        ));
    }
    let activity = string(&body, "activity").trim().to_owned();
    let facet = query_value(query.as_deref(), "facet").unwrap_or_default();
    match solstone_core_facets::activity_is_available(&root, &facet, &activity) {
        Ok(true) => {}
        Ok(false) => return not_found(activity),
        Err(error) => return internal(error.to_string()),
    }
    if facet.is_empty() {
        return invalid(http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.facet.must.not.be.empty",
        ));
    }
    let (anchor, segments) = match body.get("since_segment") {
        Some(value) if !value.is_null() => (
            activity_value_string(value),
            vec![Value::String(activity_value_string(value))],
        ),
        _ => (
            format!("user_{}", clock.now().timestamp().as_millisecond()),
            Vec::new(),
        ),
    };
    let span_id = solstone_core_system::activity_state::make_activity_id(&activity, &anchor);
    let description = {
        let description = string(&body, "description").trim().to_owned();
        if description.is_empty() {
            title.clone()
        } else {
            description
        }
    };
    let participation_provided = body.contains_key("participation");
    let participation = if participation_provided {
        resolve_participation(&root, &facet, &day, &span_id, body.get("participation"))
    } else {
        Ok(Vec::new())
    };
    let participation = match participation {
        Ok(value) => value,
        Err(error) => return internal(error),
    };
    let mut record = Map::new();
    record.insert("id".to_owned(), json!(span_id));
    record.insert("activity".to_owned(), json!(activity));
    record.insert("title".to_owned(), json!(title));
    record.insert("description".to_owned(), json!(description));
    record.insert("details".to_owned(), json!(string(&body, "details")));
    record.insert("segments".to_owned(), Value::Array(segments));
    record.insert("active_entities".to_owned(), json!([]));
    record.insert(
        "created_at".to_owned(),
        json!(clock.now().timestamp().as_millisecond()),
    );
    record.insert("source".to_owned(), json!(source));
    record.insert("hidden".to_owned(), json!(false));
    let mut fields = vec!["activity", "title", "description", "details", "source"];
    if participation_provided {
        record.insert("participation".to_owned(), Value::Array(participation));
        fields.push("participation");
    }
    record.insert("edits".to_owned(), json!([{"timestamp":utc_z(clock.now().timestamp(), Precision::Secs),"actor":"cli:create","fields":fields,"note":"created"}]));
    match solstone_core_facets::append_activity_record(&root, &facet, &day, record) {
        Ok(AppendOutcome::Written(record)) => {
            match_pictures_again(&root, &clock, &day, &record);
            if let Err(error) = solstone_core_facets::append_action_log_for_day(
                &root,
                Some(&facet),
                "call",
                "agent",
                "activity_create",
                json!({"id":span_id,"activity":activity,"source":source}),
                &day,
            ) {
                return internal(error.to_string());
            }
            Json(payload(record)).into_response()
        }
        Ok(AppendOutcome::AlreadyExists) => already_exists(span_id),
        Err(error) => store_error(error),
    }
}

async fn day_view(
    locale: Option<axum::Extension<solstone_core_convey_http::coalesce::ResponseLocale>>,
    State((root, _)): State<(PathBuf, Clock)>,
    RoutePath(day): RoutePath<String>,
    RawQuery(query): RawQuery,
) -> Response {
    if !is_day_key(&day) {
        return invalid_day_not_found();
    }
    let locale = solstone_core_convey_http::window_catalog::response_locale(locale);
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::ActivitiesDayView,
        move || match view::build_view_in(&root, &day, query.as_deref(), locale) {
            Ok(val) => Json(val).into_response(),
            Err(err) => internal(err),
        },
    )
    .await
}

async fn activities_index(
    State((root, clock)): State<(PathBuf, Clock)>,
    RawQuery(query): RawQuery,
) -> Response {
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::ActivitiesIndex,
        move || {
            let counts =
                view::compute_day_counts_with_calendar(&root, query.as_deref(), &today(&clock));
            Json(crate::date_nav::date_nav_index(&counts)).into_response()
        },
    )
    .await
}

async fn activities_stats(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath(month): RoutePath<String>,
    RawQuery(query): RawQuery,
) -> Response {
    if !crate::segments::is_month(&month) {
        return http::error(
            "invalid_month",
            "journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used",
            http::Detail::catalog(
                "journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm",
            ),
            StatusCode::BAD_REQUEST,
        );
    }
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::ActivitiesMonthStats,
        move || {
            let counts =
                view::compute_day_counts_with_calendar(&root, query.as_deref(), &today(&clock));
            let filtered: std::collections::BTreeMap<String, usize> = counts
                .into_iter()
                .filter(|(day, _)| day.starts_with(&month))
                .collect();
            Json(filtered).into_response()
        },
    )
    .await
}

async fn update(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    let is_owner = headers.get(ACTOR_HEADER).and_then(|v| v.to_str().ok()) == Some(ACTOR_OWNER);
    let (actor, log_source, log_actor) = if is_owner {
        ("owner:update", "app", "activities")
    } else {
        ("cli:update", "call", "agent")
    };
    mutate_update(
        &root, &clock, day, span_id, query, body, actor, log_source, log_actor,
    )
    .await
}

/// Ask the journal to think the corrected day again, once the correction has
/// been saved: every activity in `activities`, and the day's briefing. The
/// correction stands either way; the reply says whether the ask was saved too,
/// so a client never repeats the correction to get one.
fn request_correction_thinking(
    root: &Path,
    day: &str,
    activities: &[solstone_core_system::owner_ask::AskedActivity],
) -> Result<(), solstone_core_system::owner_ask::AskError> {
    #[cfg(test)]
    {
        solstone_core_system::owner_ask::record(
            root,
            day,
            activities,
            true,
            jiff::Timestamp::now().as_millisecond(),
        )
        .map(|_| ())
    }
    #[cfg(not(test))]
    {
        solstone_core_system::owner_ask::ask_corrected(root, day, activities)
    }
}

fn think_again_over(
    root: &Path,
    day: &str,
    activities: &[solstone_core_system::owner_ask::AskedActivity],
) -> Map<String, Value> {
    match request_correction_thinking(root, day, activities) {
        Ok(()) => Map::from_iter([("asked".to_owned(), Value::Bool(true))]),
        Err(error) => Map::from_iter([
            ("asked".to_owned(), Value::Bool(false)),
            (
                "ask_reason".to_owned(),
                Value::String(error.reason_code().to_owned()),
            ),
        ]),
    }
}

fn edit_refused(refusal: solstone_core_facets::EditRefusal) -> Response {
    http::error(
        refusal.reason_code(),
        "journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed",
        solstone_core_facets::ActivityRecordStoreError::EditRefused(refusal)
            .to_string()
            .into(),
        if refusal == solstone_core_facets::EditRefusal::OutOfRange {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::CONFLICT
        },
    )
}

pub(crate) fn not_asked() -> Map<String, Value> {
    Map::from_iter([("asked".to_owned(), Value::Bool(false))])
}

fn with_ask(record: ActivityRecord, ask: Map<String, Value>) -> Response {
    let mut body = payload(record);
    if let Value::Object(body) = &mut body {
        body.extend(ask);
    }
    Json(body).into_response()
}

async fn remove_edit(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    if headers.get(ACTOR_HEADER).and_then(|v| v.to_str().ok()) != Some(ACTOR_OWNER) {
        return http::error(
            "activity_owner_only",
            "journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction",
            http::Detail::catalog(
                "journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner",
            ),
            StatusCode::FORBIDDEN,
        );
    }
    let facet = query_value(query.as_deref(), "facet").unwrap_or_default();
    if facet.is_empty() {
        return not_found(span_id);
    }
    let body = object_body(&body);
    let (Some(position), Some(edit_timestamp), Some(edit_actor)) = (
        body.get("position")
            .and_then(Value::as_u64)
            .and_then(|position| usize::try_from(position).ok()),
        body.get("timestamp").and_then(Value::as_str),
        body.get("actor").and_then(Value::as_str),
    ) else {
        return invalid(http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the",
        ));
    };
    let removed_at = utc_z(clock.now().timestamp(), Precision::Secs);
    if let Some(response) = lines::remove_lines_edit(
        &root,
        &facet,
        &day,
        &span_id,
        position,
        edit_timestamp,
        edit_actor,
        &removed_at,
    ) {
        return response;
    }
    match solstone_core_facets::remove_activity_edit(
        &root,
        &facet,
        &day,
        &span_id,
        position,
        edit_timestamp,
        edit_actor,
        &removed_at,
    ) {
        Ok(Some(record)) => {
            // A correction made over a stretch comes off every activity it
            // stands on, and each of them is thought about again.
            let others = record
                .get("edits")
                .and_then(Value::as_array)
                .and_then(|edits| edits.get(position))
                .and_then(Value::as_object)
                .and_then(solstone_core_facets::stretch::edit_stretch_id)
                .map(|stretch| {
                    solstone_core_facets::stretch::remove_over_stretch(
                        &root,
                        &day,
                        &facet,
                        &span_id,
                        stretch,
                        &removed_at,
                    )
                    .0
                })
                .unwrap_or_default();
            // No talent reads a body record, so taking back its edit owes nothing.
            let ask =
                if solstone_core_facets::is_body_record(&record) {
                    not_asked()
                } else {
                    let activities =
                        std::iter::once((facet.clone(), span_id.clone()))
                            .chain(others.into_iter().map(|copy| (copy.facet, copy.id)))
                            .map(|(facet, activity)| {
                                solstone_core_system::owner_ask::AskedActivity { facet, activity }
                            })
                            .collect::<Vec<_>>();
                    think_again_over(&root, &day, &activities)
                };
            if let Err(error) = solstone_core_facets::append_action_log_for_day(
                &root,
                Some(&facet),
                "app",
                "activities",
                "activity_edit_remove",
                json!({"id":span_id,"position":position}),
                &day,
            ) {
                return internal(error.to_string());
            }
            with_ask(record, ask)
        }
        Ok(None) | Err(solstone_core_facets::ActivityRecordStoreError::MissingDayFile { .. }) => {
            not_found(span_id)
        }
        Err(solstone_core_facets::ActivityRecordStoreError::EditRefused(refusal)) => {
            edit_refused(refusal)
        }
        Err(error) => store_error(error),
    }
}

async fn mute(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    let is_owner = headers.get(ACTOR_HEADER).and_then(|v| v.to_str().ok()) == Some(ACTOR_OWNER);
    let (actor, log_source, log_actor) = if is_owner {
        ("owner:mute", "app", "activities")
    } else {
        ("cli:mute", "call", "agent")
    };
    set_hidden(
        &root, &clock, day, span_id, query, body, true, actor, log_source, log_actor,
    )
}

async fn unmute(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    let is_owner = headers.get(ACTOR_HEADER).and_then(|v| v.to_str().ok()) == Some(ACTOR_OWNER);
    let (actor, log_source, log_actor) = if is_owner {
        ("owner:unmute", "app", "activities")
    } else {
        ("cli:unmute", "call", "agent")
    };
    set_hidden(
        &root, &clock, day, span_id, query, body, false, actor, log_source, log_actor,
    )
}

#[allow(clippy::too_many_arguments)]
async fn mutate_update(
    root: &Path,
    clock: &Clock,
    day: String,
    span_id: String,
    query: Option<String>,
    body: Bytes,
    actor: &str,
    log_source: &str,
    log_actor: &str,
) -> Response {
    let facet = query_value(query.as_deref(), "facet").unwrap_or_default();
    if facet.is_empty() {
        return not_found(span_id);
    }
    let body = object_body(&body);
    let Some(patch) = body.get("patch").and_then(Value::as_object) else {
        return invalid(http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty",
        ));
    };
    if patch.is_empty() {
        return invalid(http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.patch.must.not.be.empty",
        ));
    }
    let disallowed = patch
        .keys()
        .filter(|key| {
            !matches!(
                key.as_str(),
                "title" | "description" | "details" | "playback"
            )
        })
        .cloned()
        .collect::<Vec<_>>();
    if !disallowed.is_empty() {
        return invalid(http::Detail::with_arg(
            "journal.window.facets.activities.response.detail.disallowed.fields",
            "field_list",
            disallowed.join(", "),
        ));
    }
    if patch
        .get("playback")
        .is_some_and(|value| !value.is_boolean())
    {
        return invalid(http::Detail::catalog(
            "journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false",
        ));
    }
    let note = activity_value_or_empty(body.get("note"));
    let timestamp = utc_z(clock.now().timestamp(), Precision::Secs);
    // Words on a body record in a group the owner hid through another member
    // are hidden with it, in the same write, so they never reach search.
    let joins_hidden = match joins_a_hidden_group(root, &facet, &day, &span_id) {
        Ok(joins) => joins,
        Err(error) => return internal(error),
    };
    let mut patch = patch.clone();
    if joins_hidden {
        patch.insert("hidden".to_owned(), Value::Bool(true));
    }
    let patch = &patch;
    let words_changed = ["title", "description", "details"]
        .iter()
        .any(|field| patch.contains_key(*field));
    // The owner's account and recording mark hold for every activity over the
    // same stretch, in any facet; each of those is thought about again too.
    if actor == "owner:update" {
        let applied = solstone_core_system::owner_activity::apply_owner_activity_correction(
            root,
            &facet,
            &day,
            &span_id,
            patch,
            &note,
            &timestamp,
            log_source,
            log_actor,
            |_| Ok(()),
            &Map::new(),
            false,
            Some(&request_correction_thinking),
        );
        match applied {
            Ok(applied) => {
                let Some(record) = applied.correction.record else {
                    return not_found(span_id);
                };
                if words_changed {
                    match_pictures_again(root, clock, &day, &record);
                }
                if applied.action_log_failed {
                    return internal("action log failed".to_string());
                }
                if joins_hidden {
                    queue_hidden_activity(root, &facet, &day, &span_id);
                }
                let ask = if applied.asked {
                    Map::from_iter([("asked".to_owned(), Value::Bool(true))])
                } else if let Some(reason) = applied.ask_reason {
                    Map::from_iter([
                        ("asked".to_owned(), Value::Bool(false)),
                        ("ask_reason".to_owned(), Value::String(reason)),
                    ])
                } else {
                    not_asked()
                };
                with_ask(record, ask)
            }
            Err(solstone_core_facets::ActivityRecordStoreError::MissingDayFile { .. }) => {
                not_found(span_id)
            }
            Err(error) => store_error(error),
        }
    } else {
        let saved = solstone_core_facets::update_activity_record(
            root, &facet, &day, &span_id, patch, actor, &note, &timestamp,
        );
        match saved {
            Ok(Some(record)) => {
                let ask = not_asked();
                if words_changed {
                    match_pictures_again(root, clock, &day, &record);
                }
                if let Err(error) = solstone_core_facets::append_action_log_for_day(
                    root,
                    Some(&facet),
                    log_source,
                    log_actor,
                    "activity_update",
                    json!({"id":span_id,"fields":patch.keys().collect::<Vec<_>>() }),
                    &day,
                ) {
                    return internal(error.to_string());
                }
                if joins_hidden {
                    queue_hidden_activity(root, &facet, &day, &span_id);
                }
                with_ask(record, ask)
            }
            Ok(None)
            | Err(solstone_core_facets::ActivityRecordStoreError::MissingDayFile { .. }) => {
                not_found(span_id)
            }
            Err(error) => store_error(error),
        }
    }
}

/// Whether `span_id` is a body record not hidden itself whose group has a
/// member the owner hid. A group that can't be read is an error, not a group
/// of one: words written beside a hidden member must not read as visible.
fn joins_a_hidden_group(
    root: &Path,
    facet: &str,
    day: &str,
    span_id: &str,
) -> Result<bool, String> {
    // A record that isn't a body record, or that the day can't say, is the
    // write's to report.
    let Ok(records) = solstone_core_location::body_records::stored_body_records(root, facet, day)
    else {
        return Ok(false);
    };
    if !records
        .iter()
        .any(|record| record.id == span_id && !record.hidden)
    {
        return Ok(false);
    }
    let members = solstone_core_location::body_records::owner_group(root, facet, day, span_id)
        .map_err(|error| error.to_string())?;
    Ok(members.iter().any(|member| member.hidden))
}

/// The owner takes one body account out of the group it was put in: it never
/// groups with the others again. Nothing reverses it, nothing is deleted or
/// moved, and nothing is asked of thinking.
async fn separate(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
) -> Response {
    if headers.get(ACTOR_HEADER).and_then(|v| v.to_str().ok()) != Some(ACTOR_OWNER) {
        return http::error(
            "activity_owner_only",
            "journal.window.facets.activities.response.error.message.only.you.can.separate.a.group",
            http::Detail::catalog(
                "journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner",
            ),
            StatusCode::FORBIDDEN,
        );
    }
    let facet = query_value(query.as_deref(), "facet").unwrap_or_default();
    if facet.is_empty() {
        return not_found(span_id);
    }
    let members =
        match solstone_core_location::body_records::owner_group(&root, &facet, &day, &span_id) {
            Ok(members) => members,
            Err(error) => return internal(error.to_string()),
        };
    let Some(record) = members
        .iter()
        .find(|member| member.id == span_id && member.facet == facet && member.day == day)
        .cloned()
    else {
        return not_found(span_id);
    };
    let others = members
        .into_iter()
        .filter(|member| !(member.id == span_id && member.facet == facet && member.day == day))
        .collect::<Vec<_>>();
    if others.is_empty() {
        return http::error(
            "activity_not_grouped",
            "journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything",
            http::Detail::catalog(
                "journal.window.facets.activities.response.error.detail.only.a.record.in.a.group",
            ),
            StatusCode::CONFLICT,
        );
    }
    let timestamp = utc_z(clock.now().timestamp(), Precision::Secs);
    if let Err(error) =
        solstone_core_location::body_records::separate_account(&root, &record, &others, &timestamp)
    {
        return internal(error.to_string());
    }
    if let Err(error) = solstone_core_facets::append_action_log_for_day(
        &root,
        Some(&facet),
        "app",
        "activities",
        "activity_separate",
        json!({"id": span_id, "from": others.iter().map(|other| &other.id).collect::<Vec<_>>()}),
        &day,
    ) {
        return internal(error.to_string());
    }
    Json(json!({"id": span_id, "separated": true})).into_response()
}

#[allow(clippy::too_many_arguments)]
fn set_hidden(
    root: &Path,
    clock: &Clock,
    day: String,
    span_id: String,
    query: Option<String>,
    body: Bytes,
    hidden: bool,
    actor: &str,
    log_source: &str,
    log_actor: &str,
) -> Response {
    let facet = query_value(query.as_deref(), "facet").unwrap_or_default();
    if facet.is_empty() {
        return not_found(span_id);
    }
    let response = set_hidden_in_facet(
        root, clock, &facet, &day, &span_id, body, hidden, actor, log_source, log_actor,
    );
    // Every call queues the activity's outputs and its day, changed, unchanged
    // or refused, before answering, so a retry after a lost queue puts search
    // right.
    queue_hidden_activity(root, &facet, &day, &span_id);
    response
}

/// Queue for search what a hide or unhide of one activity changes: its
/// outputs folder and its day file.
fn queue_hidden_activity(root: &Path, facet: &str, day: &str, span_id: &str) {
    let day_dir = root.join("facets").join(facet).join("activities");
    for path in [
        day_dir.join(day).join(span_id),
        day_dir.join(format!("{day}.jsonl")),
    ] {
        if let Err(error) = solstone_core_indexer_todo::enqueue_path(root, &path) {
            log::warn!(
                target: "solstone::indexer",
                "activity hide not queued for search path={} cause={error}",
                path.display()
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn set_hidden_in_facet(
    root: &Path,
    clock: &Clock,
    facet: &str,
    day: &str,
    span_id: &str,
    body: Bytes,
    hidden: bool,
    actor: &str,
    log_source: &str,
    log_actor: &str,
) -> Response {
    let (facet, day, span_id) = (facet.to_owned(), day.to_owned(), span_id.to_owned());
    let body = object_body(&body);
    let reason = body.get("reason").and_then(Value::as_str);
    let timestamp = utc_z(clock.now().timestamp(), Precision::Secs);
    match solstone_core_facets::set_activity_hidden(
        root, &facet, &day, &span_id, hidden, actor, reason, &timestamp,
    ) {
        Ok(Some(record)) => {
            // A body record's group hides and unhides as one: every member.
            if solstone_core_facets::is_body_record(&record) {
                // A group that can't be read is an error, not a group of one:
                // a member left as it was must not read as done. Retrying is safe.
                let members = match solstone_core_location::body_records::owner_group(
                    root, &facet, &day, &span_id,
                ) {
                    Ok(members) => members,
                    Err(error) => return internal(error.to_string()),
                };
                for member in members.iter().filter(|member| member.id != span_id) {
                    if let Err(error) = solstone_core_facets::set_activity_hidden(
                        root,
                        &member.facet,
                        &member.day,
                        &member.id,
                        hidden,
                        actor,
                        reason,
                        &timestamp,
                    ) {
                        return store_error(error);
                    }
                }
            }
            // A hidden activity keeps its pictures: matching the day again would
            // also give them to a neighbour.
            if !hidden {
                match_pictures_again(root, clock, &day, &record);
            }
            let action = if hidden {
                "activity_mute"
            } else {
                "activity_unmute"
            };
            if let Err(error) = solstone_core_facets::append_action_log_for_day(
                root,
                Some(&facet),
                log_source,
                log_actor,
                action,
                json!({"id":span_id,"reason":reason}),
                &day,
            ) {
                return internal(error.to_string());
            }
            Json(payload(record)).into_response()
        }
        Ok(None) | Err(solstone_core_facets::ActivityRecordStoreError::MissingDayFile { .. }) => {
            not_found(span_id)
        }
        Err(error) => store_error(error),
    }
}

/// Has the day's pictures matched to its activities again, because the words or
/// the presence of one that isn't a body record changed. The change is already
/// saved, so one that can't be asked for is only logged.
fn match_pictures_again(root: &Path, clock: &Clock, day: &str, record: &ActivityRecord) {
    if solstone_core_facets::is_body_record(record) {
        return;
    }
    let now_ms = clock.now().timestamp().as_millisecond();
    if let Err(error) =
        solstone_core_facets::mark_day_media_pending(root, day, now_ms, false, "activity_changed")
    {
        log::warn!("the pictures of {day} were not asked to be matched again: {error}");
    }
}

fn resolve_participation(
    root: &Path,
    facet: &str,
    day: &str,
    record_id: &str,
    raw: Option<&Value>,
) -> Result<Vec<Value>, String> {
    // Python routes.py:_resolve_participation_entity_ids calls
    // load_entities(facet=facet, day=day), i.e. this facet day's detected rows.
    let journal_entities =
        solstone_core_entity::load_all_journal_entities(root).map_err(|error| error.to_string())?;
    let principal_id = {
        let principals: Vec<&str> = journal_entities
            .iter()
            .filter(|entity| {
                entity.is_principal() && solstone_core_entity::is_admissible_person(entity)
            })
            .map(|entity| entity.id.as_str())
            .collect();
        (principals.len() == 1).then(|| principals[0].to_owned())
    };
    let live = solstone_core_entity::LiveTypes::of(&journal_entities);
    let owner_names = solstone_core_entity::journal_identity_names(root);
    let mut polite_guards = solstone_core_entity::polite_guards_from_entities(
        &journal_entities,
        owner_names.iter().map(String::as_str),
    );
    let (entities, polite_meta): (Vec<_>, Vec<_>) = read_detected_entities(root, facet, day)
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter_map(|entity| entity.as_object().cloned())
        .map(|entity| {
            let entity_type = entity.get("type").and_then(Value::as_str);
            let is_person = solstone_core_entity::entity_type_is_person(entity_type);
            let name = entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let id =
                live.row_entity_id(entity.get("id").and_then(Value::as_str), &name, entity_type);
            let is_principal = (principal_id.is_some() && id.as_deref() == principal_id.as_deref())
                || (is_person && polite_guards.matches_unshadowed_principal(&name));
            let res = EntityResolutionEntity {
                id,
                name,
                aka: string_values(&entity, "aka"),
                emails: string_values(&entity, "emails"),
                blocked: entity
                    .get("blocked")
                    .is_some_and(solstone_core_facets::activity_value_truthy),
            };
            let meta = solstone_core_entity::PoliteCandidateMeta::typed(entity_type, is_principal);
            (res, meta)
        })
        .unzip();
    // Raw day detections are unpromoted mentions (and may include polite forms
    // of the owner, e.g. `"田中さん"` with slug `"tian_zhong_san"`): feed only
    // `conflicting_titles` so they never poison `other_person_guard_bases`.
    for (entity, meta) in entities.iter().zip(polite_meta.iter()) {
        if !meta.is_person || entity.name.is_empty() {
            continue;
        }
        let forms =
            std::iter::once(entity.name.as_str()).chain(entity.aka.iter().map(String::as_str));
        polite_guards.record_blocked_person_forms(forms);
    }
    raw.and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|entry| {
            let mut entry = entry.as_object().cloned().unwrap_or_default();
            let query = string(&entry, "name");
            let entity_id = solstone_core_entity::activity_name_with_polite_meta(
                root,
                &query,
                &entities,
                &polite_meta,
                Some(&polite_guards),
                solstone_core_entity::NameOf::PERSON,
                facet,
                json!({"lane":"apps.activities.create","facet":facet,"day":day,"record_id":record_id,"field":"participation.name"}),
                90.0,
            )
            .map_err(|error| error.to_string())?
            .entity_id
            .map_or(Value::Null, Value::String);
            entry.insert("entity_id".to_owned(), entity_id);
            Ok(Value::Object(entry))
        })
        .collect::<Result<Vec<_>, String>>()
}

fn payload(mut record: ActivityRecord) -> Value {
    // Never leak unhydrated raw media coordinates or owner overrides on sibling routes.
    solstone_core_facets::strip_raw_activity_media(&mut record);
    let markdown = produce_chunks_by_shape(Family::Activity, None, std::slice::from_ref(&record))
        .chunks
        .into_iter()
        .next()
        .map(|chunk| chunk.content)
        .unwrap_or_default();
    solstone_core_format::content::strip_visual_origins(&mut record);
    json!({"record":record,"markdown":markdown})
}

fn require_media_owner(headers: &axum::http::HeaderMap) -> Option<Response> {
    if headers.get(ACTOR_HEADER).and_then(|v| v.to_str().ok()) != Some(ACTOR_OWNER) {
        return Some(
            (
                StatusCode::FORBIDDEN,
                Json(json!({"error": "activity_owner_only"})),
            )
                .into_response(),
        );
    }
    None
}

fn parse_still_key(body: &Map<String, Value>) -> Option<solstone_core_facets::VisualStillKey> {
    let source = body.get("key").and_then(Value::as_object).unwrap_or(body);
    let day = string(source, "day").trim().to_owned();
    let stream = string(source, "stream").trim().to_owned();
    let segment = string(source, "segment").trim().to_owned();
    let artifact_selector = string(source, "artifact_selector").trim().to_owned();
    if day.is_empty() || stream.is_empty() || segment.is_empty() || artifact_selector.is_empty() {
        return None;
    }
    Some(solstone_core_facets::VisualStillKey {
        day,
        stream,
        segment,
        artifact_selector,
    })
}

fn media_store_error_response(
    span_id: String,
    err: solstone_core_facets::ActivityMediaStoreError,
) -> Response {
    match err {
        solstone_core_facets::ActivityMediaStoreError::NotFound(_)
        | solstone_core_facets::ActivityMediaStoreError::StillNotLive(_) => not_found(span_id),
        solstone_core_facets::ActivityMediaStoreError::Hidden(_) => (
            StatusCode::CONFLICT,
            Json(json!({"error": "activity_hidden"})),
        )
            .into_response(),
        solstone_core_facets::ActivityMediaStoreError::Store(
            solstone_core_facets::ActivityRecordStoreError::MissingDayFile { .. },
        ) => not_found(span_id),
        other => internal(other.to_string()),
    }
}

fn hydrated_media_response(
    root: &std::path::Path,
    record: &ActivityRecord,
    extra: Option<(&str, Value)>,
) -> Response {
    let mut cache = solstone_core_facets::ActivityMediaCache::new();
    let (media, removed_media) =
        solstone_core_facets::hydrate_activity_media_cached(root, record, &mut cache);
    let mut obj = Map::new();
    obj.insert("media".to_owned(), json!(media));
    obj.insert("removed_media".to_owned(), json!(removed_media));
    if let Some((k, v)) = extra {
        obj.insert(k.to_owned(), v);
    }
    Json(Value::Object(obj)).into_response()
}

async fn media_remove(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    if let Some(resp) = require_media_owner(&headers) {
        return resp;
    }
    let body = object_body(&body);
    let facet = query_value(query.as_deref(), "facet")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| string(&body, "facet").trim().to_owned());
    if facet.is_empty() {
        return not_found(span_id);
    }
    let Some(key) = parse_still_key(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid_media_key"})),
        )
            .into_response();
    };
    let coord = solstone_core_facets::ActivityCoord {
        facet,
        day,
        id: span_id.clone(),
    };
    let now_iso = utc_z(clock.now().timestamp(), Precision::Secs);
    match solstone_core_facets::remove_activity_media_link(&root, &coord, &key, &now_iso) {
        Ok(updated) => hydrated_media_response(&root, &updated, None),
        Err(err) => media_store_error_response(span_id, err),
    }
}

async fn media_restore(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    if let Some(resp) = require_media_owner(&headers) {
        return resp;
    }
    let body = object_body(&body);
    let facet = query_value(query.as_deref(), "facet")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| string(&body, "facet").trim().to_owned());
    if facet.is_empty() {
        return not_found(span_id);
    }
    let Some(key) = parse_still_key(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid_media_key"})),
        )
            .into_response();
    };
    let coord = solstone_core_facets::ActivityCoord {
        facet,
        day,
        id: span_id.clone(),
    };
    let now_iso = utc_z(clock.now().timestamp(), Precision::Secs);
    match solstone_core_facets::restore_activity_media_link(&root, &coord, &key, &now_iso) {
        Ok(updated) => hydrated_media_response(&root, &updated, None),
        Err(err) => media_store_error_response(span_id, err),
    }
}

async fn media_move(
    State((root, clock)): State<(PathBuf, Clock)>,
    RoutePath((day, span_id)): RoutePath<(String, String)>,
    RawQuery(query): RawQuery,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    if let Some(resp) = require_media_owner(&headers) {
        return resp;
    }
    let body = object_body(&body);
    let facet = query_value(query.as_deref(), "facet")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| string(&body, "facet").trim().to_owned());
    if facet.is_empty() {
        return not_found(span_id);
    }
    let Some(key) = parse_still_key(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid_media_key"})),
        )
            .into_response();
    };
    let Some(target) = body.get("target").and_then(Value::as_object) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "missing_target"})),
        )
            .into_response();
    };
    let dst_facet = string(target, "facet").trim().to_owned();
    let dst_day = string(target, "day").trim().to_owned();
    let dst_id = string(target, "id").trim().to_owned();
    if dst_facet.is_empty() || dst_day.is_empty() || dst_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid_target"})),
        )
            .into_response();
    }
    let src = solstone_core_facets::ActivityCoord {
        facet,
        day,
        id: span_id.clone(),
    };
    let dst = solstone_core_facets::ActivityCoord {
        facet: dst_facet,
        day: dst_day,
        id: dst_id,
    };
    let now_iso = utc_z(clock.now().timestamp(), Precision::Secs);
    match solstone_core_facets::move_activity_media_link(&root, &src, &dst, &key, &now_iso) {
        Ok((updated_src, target_title)) => hydrated_media_response(
            &root,
            &updated_src,
            Some(("target_title", json!(target_title))),
        ),
        Err(err) => media_store_error_response(span_id, err),
    }
}
fn query_value(query: Option<&str>, wanted: &str) -> Option<String> {
    query.unwrap_or_default().split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        (key == wanted).then(|| value.to_owned())
    })
}
fn object_body(bytes: &[u8]) -> Map<String, Value> {
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default()
}
fn string(record: &Map<String, Value>, key: &str) -> String {
    activity_value_or_empty(record.get(key))
}
fn string_values(record: &Map<String, Value>, key: &str) -> Vec<String> {
    record
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
fn invalid(detail: http::Detail) -> Response {
    http::error(
        "activity_invalid",
        "journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be",
        detail,
        StatusCode::BAD_REQUEST,
    )
}
fn not_found(detail: String) -> Response {
    http::error(
        "activity_not_found",
        "journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the",
        detail.into(),
        StatusCode::NOT_FOUND,
    )
}
fn already_exists(detail: String) -> Response {
    http::error(
        "activity_already_exists",
        "journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created",
        detail.into(),
        StatusCode::CONFLICT,
    )
}
pub(crate) fn internal(detail: String) -> Response {
    http::error(
        "internal_error",
        "journal.window.facets.activities.response.error.message.that.request.didn.t.finish",
        detail.into(),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}
fn store_error(error: solstone_core_facets::ActivityRecordStoreError) -> Response {
    if let solstone_core_facets::ActivityRecordStoreError::BodyRecordMoving { detail } = &error {
        return http::error(
            "activity_moving",
            "journal.window.facets.activities.response.error.message.this.record.is.being.moved.you",
            detail.clone().into(),
            StatusCode::CONFLICT,
        );
    }
    if matches!(
        error,
        solstone_core_facets::ActivityRecordStoreError::Lock(
            solstone_core_journal_io::LockError::Timeout(_)
        )
    ) {
        http::error(
            "activities_busy",
            "journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right",
            http::Detail::catalog(
                "journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right",
            ),
            StatusCode::SERVICE_UNAVAILABLE,
        )
    } else {
        internal(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::{path::Path, time::Duration};

    use axum::{
        Router,
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use serde_json::{Value, json};
    use solstone_core_journal_io::{LockError, LockTimeout};
    use tower::ServiceExt;

    use super::*;
    use crate::test_support::{fixed_clock, later_clock, phase_root, write};

    #[test]
    fn visual_origins_change_cli_markdown_only() {
        let raw = json!({"id":"a","stream":"photos","segments":["120000_0"],
            "_visual_input":{"kind":"photo","stream":"photos","segments":["120000_0"]},
            "participation":[{"name":"Mira","role":"visible","source":"screen","_visual_origin":"photo"}]});
        let result = payload(raw.as_object().unwrap().clone());
        let plain = payload(result["record"].as_object().unwrap().clone());
        assert_eq!(
            result["record"],
            json!({"id":"a","stream":"photos","segments":["120000_0"],
            "participation":[{"name":"Mira","role":"visible","source":"screen"}]})
        );
        assert_ne!(result["markdown"], plain["markdown"]);
        assert!(result["markdown"].as_str().unwrap().contains("Mira"));
    }

    fn gated(root: &Path, clock: Clock) -> Router {
        solstone_core_convey_shell::session_gate::apply_layer(
            routes(root.to_path_buf(), clock),
            root.to_path_buf(),
        )
    }

    async fn request(
        router: Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder().method(method).uri(uri);
        if body.is_some() {
            request = request.header(header::CONTENT_TYPE, "application/json");
        }
        let body = body
            .map(|body| Body::from(serde_json::to_vec(&body).expect("request JSON")))
            .unwrap_or_else(Body::empty);
        let response = router
            .oneshot(request.body(body).expect("request"))
            .await
            .expect("response");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, body)
    }

    fn create_body(since_segment: Option<&str>) -> Value {
        let mut body = json!({"title":"Planning","activity":"meeting"});
        if let Some(since_segment) = since_segment {
            body["since_segment"] = Value::String(since_segment.to_owned());
        }
        body
    }

    fn day_path(root: &Path) -> std::path::PathBuf {
        root.join("facets/work/activities/20260510.jsonl")
    }

    #[tokio::test]
    async fn ac2a_create_guard_same_since_segment_refuses_second_create() {
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let uri = "/app/activities/api/day/20260510/records?facet=work";
        let (first, _) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            uri,
            Some(create_body(Some("111000_300"))),
        )
        .await;
        let (second, body) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            uri,
            Some(create_body(Some("111000_300"))),
        )
        .await;
        assert_eq!(first, StatusCode::OK);
        assert_eq!(second, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "activity_already_exists");
        assert_eq!(
            std::fs::read_to_string(day_path(root.path()))
                .expect("rows")
                .lines()
                .count(),
            1
        );
    }

    #[tokio::test]
    async fn ac2b_create_guard_fixed_clock_refuses_second_create() {
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let uri = "/app/activities/api/day/20260510/records?facet=work";
        let (first, _) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            uri,
            Some(create_body(None)),
        )
        .await;
        let (second, body) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            uri,
            Some(create_body(None)),
        )
        .await;
        assert_eq!(first, StatusCode::OK);
        assert_eq!(second, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "activity_already_exists");
        assert_eq!(
            std::fs::read_to_string(day_path(root.path()))
                .expect("rows")
                .lines()
                .count(),
            1
        );
    }

    #[tokio::test]
    async fn ac2c_create_guard_distinct_clock_readings_create_two_records() {
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let uri = "/app/activities/api/day/20260510/records?facet=work";
        let (first, _) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            uri,
            Some(create_body(None)),
        )
        .await;
        let (second, _) = request(
            gated(root.path(), later_clock()),
            "POST",
            uri,
            Some(create_body(None)),
        )
        .await;
        assert_eq!(first, StatusCode::OK);
        assert_eq!(second, StatusCode::OK);
        assert_eq!(
            std::fs::read_to_string(day_path(root.path()))
                .expect("rows")
                .lines()
                .count(),
            2
        );
    }

    #[tokio::test]
    async fn create_refuses_a_day_after_today_and_writes_nothing() {
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        // 18:00 in Denver on the 10th is already the 11th east of it; the 12th
        // has begun nowhere.
        let evening = Clock::new(|| {
            solstone_core_time::parse_rfc3339("2026-05-10T18:00:00-06:00").expect("clock")
        });
        let (status, body) = request(
            gated(root.path(), evening.clone()),
            "POST",
            "/app/activities/api/day/20260512/records?facet=work",
            Some(create_body(None)),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["reason_code"], "activity_invalid");
        assert!(
            !root
                .path()
                .join("facets/work/activities/20260512.jsonl")
                .exists()
        );
        assert!(!root.path().join("facets/work/logs/20260512.jsonl").exists());
        for day in ["20260510", "20260511"] {
            let (status, body) = request(
                gated(root.path(), evening.clone()),
                "POST",
                &format!("/app/activities/api/day/{day}/records?facet=work"),
                Some(create_body(None)),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{day}: {body}");
        }
    }

    #[tokio::test]
    async fn created_and_edited_times_are_true_instants_west_of_utc() {
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        // 18:00 at UTC-6 is midnight UTC the next day.
        let evening = Clock::new(|| {
            solstone_core_time::parse_rfc3339("2026-05-10T18:00:00-06:00").expect("clock")
        });
        let uri = "/app/activities/api/day/20260510/records?facet=work";
        let (status, created) = request(
            gated(root.path(), evening.clone()),
            "POST",
            uri,
            Some(create_body(None)),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let instant = solstone_core_time::parse_timestamp("2026-05-11T00:00:00Z").unwrap();
        let created = &created["record"];
        assert_eq!(created["created_at"], instant.as_millisecond());
        assert_eq!(created["edits"][0]["timestamp"], "2026-05-11T00:00:00Z");

        let id = created["id"].as_str().expect("id");
        let (status, updated) = request(
            gated(root.path(), evening),
            "POST",
            &format!("/app/activities/api/day/20260510/record/{id}/update?facet=work"),
            Some(json!({"patch":{"title":"Planning review"}})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{updated}");
        let edits = updated["record"]["edits"].as_array().expect("edits");
        assert_eq!(edits.last().unwrap()["timestamp"], "2026-05-11T00:00:00Z");
    }

    #[tokio::test]
    async fn ac3_list_hides_muted_unless_requested() {
        let root = phase_root("populated");
        let uri = "/app/activities/api/day/20260510/records?facet=work";
        let (_, visible) = request(gated(root.path(), fixed_clock()), "GET", uri, None).await;
        let (_, all) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            &format!("{uri}&include_hidden=1"),
            None,
        )
        .await;
        assert_eq!(visible["items"].as_array().expect("items").len(), 1);
        assert_eq!(all["items"].as_array().expect("items").len(), 2);
        assert_eq!(all["items"][1]["record"]["hidden"], true);
    }

    #[tokio::test]
    async fn ac4_list_without_facet_orders_two_declared_facets() {
        let root = phase_root("populated");
        write(
            &root
                .path()
                .join("facets/personal/activities/20260510.jsonl"),
            "{\"id\":\"personal_1\",\"activity\":\"meeting\",\"title\":\"Personal\",\"description\":\"Personal\",\"hidden\":false}\n",
        );
        let (_, all) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260510/records?include_hidden=1",
            None,
        )
        .await;
        let ids = all["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|item| item["record"]["id"].as_str().expect("id"))
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            ["personal_1", "meeting_100000_300", "focus_103000_300"]
        );
        let (_, scoped) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260510/records?facet=work&include_hidden=1",
            None,
        )
        .await;
        assert_eq!(scoped["items"].as_array().expect("items").len(), 2);
    }

    #[tokio::test]
    async fn ac6_update_adds_one_named_edit_with_note() {
        let root = phase_root("populated");
        let uri = "/app/activities/api/day/20260510/record/meeting_100000_300/update?facet=work";
        let (status, body) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            uri,
            Some(json!({"patch":{"title":"Retitled","details":"More"},"note":"corrected"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let edits = body["record"]["edits"].as_array().expect("edits");
        assert_eq!(edits.len(), 2);
        assert_eq!(edits[1]["fields"], json!(["title", "details"]));
        assert_eq!(edits[1]["note"], "corrected");
        assert_eq!(body["record"]["title"], "Retitled");
    }

    /// The activity paths search has been asked to read again; the hints go
    /// with it, as a drain takes them.
    fn take_queued(root: &Path) -> Vec<String> {
        let todo = root.join("indexer/todo");
        let Ok(entries) = std::fs::read_dir(&todo) else {
            return Vec::new();
        };
        let mut keys: Vec<String> = entries
            .flatten()
            .filter_map(|entry| std::fs::read(entry.path()).ok())
            .filter_map(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .filter_map(|entry| entry["key"].as_str().map(str::to_owned))
            .filter(|key| key.contains("/activities/"))
            .collect();
        keys.sort();
        std::fs::remove_dir_all(todo).unwrap();
        keys
    }

    #[tokio::test]
    async fn every_mute_and_unmute_queues_the_activity_outputs_and_day_even_unchanged() {
        let root = phase_root("populated");
        let base = "/app/activities/api/day/20260510/record/meeting_100000_300";
        let queued = [
            "facets/work/activities/20260510.jsonl".to_owned(),
            "facets/work/activities/20260510/meeting_100000_300".to_owned(),
        ];
        take_queued(root.path());
        for (verb, hidden) in [
            ("mute", true),
            ("mute", true),
            ("unmute", false),
            ("unmute", false),
        ] {
            let (status, body) = request(
                gated(root.path(), fixed_clock()),
                "POST",
                &format!("{base}/{verb}?facet=work"),
                Some(json!({})),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{verb}: {body}");
            assert_eq!(body["record"]["hidden"], hidden, "{verb}");
            // A repeat changes nothing and still queues both, so a retry
            // after a lost queue puts search right.
            assert_eq!(take_queued(root.path()), queued, "{verb}");
        }
        // A record that isn't there is refused, and queued all the same.
        let (status, _) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            "/app/activities/api/day/20260510/record/not_here/mute?facet=work",
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(
            take_queued(root.path()),
            [
                "facets/work/activities/20260510.jsonl".to_owned(),
                "facets/work/activities/20260510/not_here".to_owned(),
            ]
        );
    }

    #[tokio::test]
    async fn ac7_mute_then_unmute_each_append_an_edit() {
        let root = phase_root("populated");
        let mute_uri = "/app/activities/api/day/20260510/record/meeting_100000_300/mute?facet=work";
        let (muted, muted_body) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            mute_uri,
            Some(json!({"reason":"quiet"})),
        )
        .await;
        let (unmuted, unmuted_body) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            "/app/activities/api/day/20260510/record/meeting_100000_300/unmute?facet=work",
            Some(json!({"reason":"back"})),
        )
        .await;
        assert_eq!(muted, StatusCode::OK);
        assert_eq!(muted_body["record"]["hidden"], true);
        assert_eq!(
            muted_body["record"]["edits"]
                .as_array()
                .expect("edits")
                .len(),
            2
        );
        assert_eq!(unmuted, StatusCode::OK);
        assert_eq!(unmuted_body["record"]["hidden"], false);
        assert_eq!(
            unmuted_body["record"]["edits"]
                .as_array()
                .expect("edits")
                .len(),
            3
        );
    }

    #[tokio::test]
    async fn ac8_repeat_hidden_state_normalizes_once_then_suppresses_each_direction() {
        let root = phase_root("populated");
        write(
            &day_path(root.path()),
            "{\"id\":\"loose_mute\",\"activity\":\"meeting\",\"description\":\"Loose mute\",\"title\":false,\"details\":false,\"hidden\":false,\"edits\":{}}\n{\"id\":\"loose_unmute\",\"activity\":\"meeting\",\"description\":\"Loose unmute\",\"title\":false,\"details\":false,\"hidden\":true,\"edits\":{}}\n",
        );
        for (id, action, expected) in [
            ("loose_mute", "mute", true),
            ("loose_unmute", "unmute", false),
        ] {
            let uri = format!("/app/activities/api/day/20260510/record/{id}/{action}?facet=work");
            let (first, body) = request(
                gated(root.path(), fixed_clock()),
                "POST",
                &uri,
                Some(json!({})),
            )
            .await;
            assert_eq!(first, StatusCode::OK);
            assert_eq!(body["record"]["hidden"], expected);
            assert_eq!(
                body["record"]["title"],
                if expected {
                    "Loose mute"
                } else {
                    "Loose unmute"
                }
            );
            assert_eq!(body["record"]["details"], "");
            assert_eq!(body["record"]["edits"].as_array().expect("edits").len(), 1);
            let persisted =
                std::fs::read_to_string(day_path(root.path())).expect("normalized rows");
            let (second, repeated) = request(
                gated(root.path(), fixed_clock()),
                "POST",
                &uri,
                Some(json!({})),
            )
            .await;
            // An always-append port grows edits here; an early-return port cannot persist first-pass normalization.
            assert_eq!(second, StatusCode::OK);
            assert_eq!(
                repeated["record"]["edits"].as_array().expect("edits").len(),
                1
            );
            assert_eq!(
                std::fs::read_to_string(day_path(root.path())).expect("suppressed rows"),
                persisted
            );
        }
    }

    #[tokio::test]
    async fn ac9_missing_record_is_not_found_for_each_record_route() {
        let root = phase_root("populated");
        for (suffix, body) in [
            ("", None),
            ("/update", Some(json!({"patch":{"title":"new"}}))),
            ("/mute", Some(json!({}))),
            ("/unmute", Some(json!({}))),
        ] {
            let method = if suffix.is_empty() { "GET" } else { "POST" };
            let uri = format!("/app/activities/api/day/20260510/record/missing{suffix}?facet=work");
            let (status, response) =
                request(gated(root.path(), fixed_clock()), method, &uri, body).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{suffix}");
            assert_eq!(response["reason_code"], "activity_not_found");
            assert_eq!(response["detail"], "missing");
        }
    }

    #[tokio::test]
    async fn ac10_create_refusal_order_matches_python() {
        let root = phase_root("populated");
        let uri = "/app/activities/api/day/20260510/records?facet=work";
        for (body, code, detail) in [
            (
                json!({"activity":"missing"}),
                "activity_invalid",
                "title must not be empty",
            ),
            (
                json!({"title":"x","source":"bad","activity":"meeting"}),
                "activity_invalid",
                "source must be 'user'",
            ),
            (
                json!({"title":"x","activity":"missing"}),
                "activity_not_found",
                "missing",
            ),
            (
                json!({"title":"x","source":"bad","activity":"missing"}),
                "activity_invalid",
                "source must be 'user'",
            ),
        ] {
            let (_, response) =
                request(gated(root.path(), fixed_clock()), "POST", uri, Some(body)).await;
            assert_eq!(response["reason_code"], code);
            assert_eq!(response["detail"], detail);
        }
    }

    #[tokio::test]
    async fn ac14_gated_preinit_and_corrupt_config_do_not_create_activity_days() {
        let uri = "/app/activities/api/day/20260510/records?facet=work";
        let unestablished = phase_root("unestablished");
        let response = gated(unestablished.path(), fixed_clock())
            .oneshot(
                Request::post(uri)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&create_body(None)).expect("body"),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::FOUND);
        assert_eq!(response.headers()[header::LOCATION], "/init");
        assert!(!day_path(unestablished.path()).exists());

        let corrupt = phase_root("corrupt");
        let (status, body) = request(
            gated(corrupt.path(), fixed_clock()),
            "POST",
            uri,
            Some(create_body(None)),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "corrupt_config");
        assert!(!day_path(corrupt.path()).exists());
    }

    #[tokio::test]
    async fn participation_uses_only_the_facet_day_detected_entities() {
        let root = phase_root("populated");
        write(
            &root.path().join("entities/outside/entity.json"),
            "{\"id\":\"outside\",\"name\":\"Outside Person\",\"type\":\"person\"}\n",
        );
        write(
            &root.path().join("facets/personal/entities/20260510.jsonl"),
            "{\"id\":\"outside\",\"name\":\"Outside Person\",\"type\":\"person\"}\n",
        );
        let (status, body) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            "/app/activities/api/day/20260510/records?facet=work",
            Some(json!({"title":"Planning","activity":"meeting","participation":[{"name":"Outside Person"}]})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["record"]["participation"][0]["entity_id"], Value::Null);
    }

    #[tokio::test]
    async fn python_value_coercion_matches_create_and_update() {
        let root = phase_root("populated");
        let uri = "/app/activities/api/day/20260510/records?facet=work";
        let (_, refused) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            uri,
            Some(json!({"title":"x","activity":"meeting","source":true})),
        )
        .await;
        assert_eq!(refused["detail"], "source must be 'user'");
        let (_, created) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            uri,
            Some(json!({"title":"Fallback","activity":"meeting","description":false})),
        )
        .await;
        assert_eq!(created["record"]["description"], "Fallback");
        let (_, updated) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            "/app/activities/api/day/20260510/record/meeting_100000_300/update?facet=work",
            Some(json!({"patch":{"details":"changed"},"note":null})),
        )
        .await;
        assert_eq!(updated["record"]["edits"][1]["note"], "");
    }

    #[tokio::test]
    async fn action_log_failures_propagate_after_the_record_write() {
        let root = phase_root("populated");
        write(&root.path().join("facets/work/logs"), "not a directory");
        let (status, response) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            "/app/activities/api/day/20260510/records?facet=work",
            Some(create_body(Some("111000_300"))),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(response["reason_code"], "internal_error");
        assert_eq!(
            std::fs::read_to_string(day_path(root.path()))
                .expect("record was written before the Python-equivalent log failure")
                .lines()
                .count(),
            3
        );
    }

    #[tokio::test]
    async fn lock_timeout_uses_the_canonical_activities_busy_reason() {
        let response = store_error(solstone_core_facets::ActivityRecordStoreError::Lock(
            LockError::Timeout(LockTimeout {
                path: "activities.jsonl".into(),
                timeout: Duration::from_millis(1),
            }),
        ));
        let (parts, body) = response.into_parts();
        let body = to_bytes(body, usize::MAX).await.expect("body");
        let body: Value = serde_json::from_slice(&body).expect("JSON");
        assert_eq!(parts.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "activities_busy");
        assert_eq!(
            body["error"],
            "activities couldn't be updated right now because they were busy. try again in a moment."
        );
    }

    #[tokio::test]
    async fn the_day_counts_every_activity_its_facets_show() {
        let root = tempfile::Builder::new().tempdir_in("/var/tmp").unwrap();
        write(
            &root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1767225600}}"#,
        );
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root.path(), "home", "Home", "", "", "", None).unwrap();
        let shared =
            r#"{"id":"both","activity":"meeting","title":"Both","hidden":false,"source":"user"}"#;
        let own =
            r#"{"id":"own","activity":"meeting","title":"Own","hidden":false,"source":"user"}"#;
        write(
            &root.path().join("facets/work/activities/20260715.jsonl"),
            &format!("{shared}\n{own}"),
        );
        write(
            &root.path().join("facets/home/activities/20260715.jsonl"),
            shared,
        );
        let (status, view) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260715/view",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        // Two in work and one at home: what the page shows, whichever ids they
        // carry.
        assert_eq!(view["day_count"], 3);
        let count = |name: &str| {
            view["facets"]
                .as_array()
                .unwrap()
                .iter()
                .find(|facet| facet["name"] == name)
                .unwrap()["count"]
                .clone()
        };
        assert_eq!(count("work"), 2);
        assert_eq!(count("home"), 1);
    }

    #[tokio::test]
    async fn a_reaction_stored_with_codes_is_shown_in_words() {
        let root = tempfile::Builder::new().tempdir_in("/var/tmp").unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let coded = "ada.example liked a post by did:plc:abc234.";
        write(
            &root.path().join("facets/work/activities/20260715.jsonl"),
            &json!({"id": "a", "activity": "social", "title": coded, "description": coded,
                "stream": format!("import.bluesky.{}", "a".repeat(64)),
                "segments": ["090000_1"], "story": {"body": coded}})
            .to_string(),
        );
        for locale in ["en-US", "de"] {
            let shown = view::build_view_in(root.path(), "20260715", None, locale)
                .unwrap()
                .to_string();
            let words = solstone_core_format::reaction_display::sentence(locale, "like", None);
            assert!(shown.contains(&words.unwrap()), "{shown}");
            assert!(!shown.contains("did:plc"), "{shown}");
        }
    }

    #[tokio::test]
    async fn activities_view_contract_and_spot_check() {
        let root = tempfile::Builder::new().tempdir_in("/var/tmp").unwrap();
        write(
            &root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1767225600}}"#,
        );
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root.path(), "home", "Home", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root.path(), "m", "Muted", "", "", "", None).unwrap();
        write(
            &root.path().join("facets/m/facet.json"),
            r#"{"name":"Muted","muted":true}"#,
        );

        // Spot-check chronicle directories under day 20260715:
        std::fs::create_dir_all(root.path().join("chronicle/20260715/s1/100000_300")).unwrap();
        std::fs::create_dir_all(root.path().join("chronicle/20260715/s2/100000_300")).unwrap();
        std::fs::create_dir_all(root.path().join("chronicle/20260715/s1/100200_300")).unwrap();

        // 1. Day 20260715:
        // work: 2 visible, 2 hidden
        // home: 1 visible (shared_item)
        // m: 2 visible
        // Unscoped visible count: 2 (work) + 1 (home) = 3
        // Unscoped hidden count: 2 (work) + 0 (home) = 2
        let work_rows = r#"{"id":"spot_s1","activity":"meeting","title":"Spot S1","segments":["100000_300"],"stream":"s1","hidden":false,"source":"user"}
{"id":"spot_s2","activity":"meeting","title":"Spot S2","segments":["100000_300"],"stream":"s2","hidden":false,"source":"user"}
{"id":"spot_hid","activity":"meeting","title":"Spot Hid","segments":["100200_300"],"stream":"s1","hidden":true,"source":"user"}
{"id":"shared_item","activity":"meeting","title":"Shared Work","hidden":true,"source":"user"}"#;
        write(
            &root.path().join("facets/work/activities/20260715.jsonl"),
            work_rows,
        );

        let home_rows = r#"{"id":"shared_item","activity":"meeting","title":"Shared Home","hidden":false,"source":"user"}"#;
        write(
            &root.path().join("facets/home/activities/20260715.jsonl"),
            home_rows,
        );

        let m_rows = r#"{"id":"m1","activity":"meeting","title":"M1","hidden":false,"source":"user"}
{"id":"m2","activity":"meeting","title":"M2","hidden":false,"source":"user"}"#;
        write(
            &root.path().join("facets/m/activities/20260715.jsonl"),
            m_rows,
        );

        // GET /app/activities/api/day/20260715/view
        let (status, res) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260715/view",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(res.get("items").is_some());
        assert!(res.get("facets").is_some());
        assert!(res.get("hidden_count").is_some());

        let items = res["items"].as_array().unwrap();
        assert_eq!(items.len(), 3);
        assert_eq!(res["hidden_count"], 2);

        // Two declared facets, work and home, same activity id stored in both.
        // Hiding only the work copy removes only that item from the default list.
        assert!(
            items
                .iter()
                .any(|i| i["id"] == "shared_item" && i["facet"] == "home")
        );
        assert!(
            !items
                .iter()
                .any(|i| i["id"] == "shared_item" && i["facet"] == "work")
        );

        // Muted facet m is absent from default items and default hidden_count
        assert!(!items.iter().any(|i| i["facet"] == "m"));
        let facets = res["facets"].as_array().unwrap();
        let m_facet = facets.iter().find(|f| f["name"] == "m").unwrap();
        assert_eq!(m_facet["count"], 2);
        let work_facet = facets.iter().find(|f| f["name"] == "work").unwrap();
        assert_eq!(work_facet["count"], 2);
        let home_facet = facets.iter().find(|f| f["name"] == "home").unwrap();
        assert_eq!(home_facet["count"], 1);

        // GET .../view?facet=m lists those 2
        let (status_m, res_m) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260715/view?facet=m",
            None,
        )
        .await;
        assert_eq!(status_m, StatusCode::OK);
        assert_eq!(res_m["items"].as_array().unwrap().len(), 2);
        // facets[f].count equals the visible count ?facet=f would return, and does not change when request's own ?facet= is different
        let facets_m = res_m["facets"].as_array().unwrap();
        assert_eq!(
            facets_m.iter().find(|f| f["name"] == "work").unwrap()["count"],
            2
        );
        assert_eq!(
            facets_m.iter().find(|f| f["name"] == "home").unwrap()["count"],
            1
        );
        assert_eq!(
            facets_m.iter().find(|f| f["name"] == "m").unwrap()["count"],
            2
        );

        // With ?include_hidden=1: items length equals visible count plus hidden_count (3 + 2 = 5)
        let (status_all, res_all) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260715/view?include_hidden=1",
            None,
        )
        .await;
        assert_eq!(status_all, StatusCode::OK);
        let all_items = res_all["items"].as_array().unwrap();
        assert_eq!(all_items.len(), 5);
        assert_eq!(
            all_items.len(),
            items.len() + res["hidden_count"].as_u64().unwrap() as usize
        );
        assert!(
            all_items
                .iter()
                .any(|i| i["id"] == "shared_item" && i["facet"] == "home")
        );
        assert!(
            all_items
                .iter()
                .any(|i| i["id"] == "shared_item" && i["facet"] == "work")
        );

        // ?facet=work lists work's rows while that response's facets still shows home with home's real count
        let (status_w, res_w) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260715/view?facet=work",
            None,
        )
        .await;
        assert_eq!(status_w, StatusCode::OK);
        let work_items = res_w["items"].as_array().unwrap();
        assert_eq!(work_items.len(), 2);
        assert!(work_items.iter().all(|i| i["facet"] == "work"));
        let facets_w = res_w["facets"].as_array().unwrap();
        assert_eq!(
            facets_w.iter().find(|f| f["name"] == "home").unwrap()["count"],
            1
        );
        assert_eq!(
            facets_w.iter().find(|f| f["name"] == "work").unwrap()["count"],
            2
        );
        assert_eq!(
            facets_w.iter().find(|f| f["name"] == "m").unwrap()["count"],
            2
        );

        // The day's own total is the same whichever facet is asked for: two in
        // work and one at home, with the muted facet left out.
        assert_eq!(res["day_count"], 3);
        assert_eq!(res_w["day_count"], 3);

        // Spot-check fixture assertions:
        // Visible s1 item: stream is "s1", concurrent is true, segment stream is "s1" (not null)
        let s1_item = items.iter().find(|i| i["id"] == "spot_s1").unwrap();
        assert_eq!(s1_item["stream"], "s1");
        assert_eq!(s1_item["concurrent"], true);
        assert_eq!(s1_item["segments"][0]["stream"], "s1");

        // With include_hidden=1, hidden row on s1 is concurrent false
        let hid_item = all_items.iter().find(|i| i["id"] == "spot_hid").unwrap();
        assert_eq!(hid_item["concurrent"], false);

        // 2. Day 20260716:
        // Field fixtures: hidden reasons, edits kinds, edited_by_owner, minute cases, malformed activities.jsonl
        std::fs::create_dir_all(root.path().join("chronicle/20260716/s1/100000_3600")).unwrap();
        std::fs::create_dir_all(root.path().join("chronicle/20260716/s1/101500_600")).unwrap();
        std::fs::create_dir_all(root.path().join("chronicle/20260716/s1/235000_1200")).unwrap();

        // Write malformed activities.jsonl under work:
        write(
            &root.path().join("facets/work/activities/activities.jsonl"),
            "{\"id\":\"project_review\",\"name\":\"Project Review\"}\n{not valid json\n",
        );

        let day16_rows = r#"{"id":"h_owner","activity":"project_review","title":"H Owner","hidden":true,"edits":[{"actor":"owner:mute","fields":["hidden"],"note":"muted"}]}
{"id":"h_cmd","activity":"team_sync","title":"H Cmd","hidden":true,"edits":[{"actor":"cli:mute","fields":["hidden"],"note":"cmd mute"}]}
{"id":"h_repl","activity":"project_review","title":"H Repl","hidden":true,"edits":[{"actor":"schedule","fields":["hidden"],"note":"superseded by new_plan"}]}
{"id":"h_canc","activity":"project_review","title":"H Canc","hidden":true,"cancelled":true}
{"id":"h_other","activity":"project_review","title":"H Other","hidden":true}
{"id":"h_canc_owner","activity":"project_review","title":"H Canc Owner","hidden":true,"cancelled":true,"edits":[{"actor":"schedule","fields":["cancelled"],"note":"cancelled by schedule"},{"actor":"owner:mute","fields":["hidden"],"note":"muted by owner"}]}
{"id":"v_open","activity":"project_review","title":"V Open","hidden":false,"source":"user"}
{"id":"v_plan","activity":"project_review","title":"V Plan","hidden":false,"source":"anticipated"}
{"id":"v_detected","activity":"project_review","title":"V Detected","hidden":false}
{"id":"v_other","activity":"project_review","title":"V Other","hidden":false,"source":"custom"}
{"id":"rec_edits","activity":"project_review","title":"Edits Rec","hidden":false,"source":"user","edits":[{"actor":"activity","note":"grew"},{"actor":"schedule","note":"created by schedule"},{"actor":"schedule","note":"superseded by x"},{"actor":"schedule","note":"updated by schedule"},{"actor":"owner:update","fields":["title"],"note":"updated"},{"actor":"owner:mute","fields":["hidden"],"note":"muted"},{"actor":"owner:unmute","fields":["hidden"],"note":"unmuted"},{"actor":"cli:update","fields":["title"],"note":"cli update"},{"actor":"cli:mute","fields":["hidden"],"note":"cli mute"},{"actor":"cli:unmute","fields":["hidden"],"note":"cli unmute"},{"actor":"cli:create","fields":["title"],"note":"cli create"},{"actor":"owner:other","note":"other"},{"actor":"schedule","note":"cancelled by schedule","fields":["cancelled"]},{"actor":"schedule","note":"not cancelled","fields":["title"]}]}
{"id":"rec_owner1","activity":"project_review","title":"Owner 1","hidden":false,"source":"user","edits":[{"actor":"cli:create","fields":["title"]}]}
{"id":"rec_owner2","activity":"project_review","title":"Owner 2","hidden":false,"source":"user","edits":[{"actor":"schedule","fields":["title"]}]}
{"id":"rec_owner3","activity":"project_review","title":"Owner 3","hidden":false,"source":"user","edits":[{"actor":"cli:update","fields":["title"]}]}
{"id":"rec_owner4","activity":"project_review","title":"Owner 4","hidden":false,"source":"user","edits":[{"actor":"owner:update","fields":["title"]}]}
{"id":"rec_owner5","activity":"project_review","title":"Owner 5","hidden":false,"source":"user","edits":[{"actor":"owner:update","fields":["description"]}]}
{"id":"rec_owner6","activity":"project_review","title":"Owner 6","hidden":false,"source":"user","edits":[{"actor":"owner:update","fields":["details"]}]}
{"id":"rec_owner7","activity":"project_review","title":"Owner 7","hidden":false,"source":"user","edits":[{"actor":"owner:update","fields":["hidden"]}]}
{"id":"plan_null_start","activity":"project_review","title":"Plan Null Start","hidden":false,"source":"anticipated","start":null,"end":"10:00:00"}
{"id":"plan_midnight","activity":"project_review","title":"Plan Midnight","hidden":false,"source":"anticipated","start":"23:00:00","end":"00:30:00"}
{"id":"plan_same","activity":"project_review","title":"Plan Same","hidden":false,"source":"anticipated","start":"09:00:00","end":"09:00:00"}
{"id":"det_midnight","activity":"project_review","title":"Det Midnight","hidden":false,"segments":["235000_1200"],"stream":"s1"}
{"id":"det_longer","activity":"project_review","title":"Det Longer","hidden":false,"segments":["100000_3600","101500_600"],"stream":"s1"}
{"id":"det_no_seg","activity":"project_review","title":"Det No Seg","hidden":false}
{"id":"story_and_people","activity":"project_review","title":"Story & People","hidden":false,"source":"user","story":{"body":"Discussed quarterly roadmap"},"participation":[{"name":"Carol","role":"attendee"},{"name":"Heidi","role":"heard"},{"name":"Dave","role":"organizer"},{"name":"Mallory","role":"mentioned"},{"name":"Victor","role":"visible"},{"name":"Henry","role":"heard"}]}"#;
        write(
            &root.path().join("facets/work/activities/20260716.jsonl"),
            day16_rows,
        );

        // GET .../view?include_hidden=1 on 20260716
        let (status16, res16) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260716/view?include_hidden=1",
            None,
        )
        .await;
        assert_eq!(status16, StatusCode::OK);
        let items16 = res16["items"].as_array().unwrap();

        // Malformed activities.jsonl: activity_label is activity id with '_' replaced by spaces
        let team_sync = items16.iter().find(|i| i["id"] == "h_cmd").unwrap();
        assert_eq!(team_sync["activity_label"], "team sync");
        let proj_rev = items16.iter().find(|i| i["id"] == "v_open").unwrap();
        assert_eq!(proj_rev["activity_label"], "project review");

        // hidden_reason assertions
        assert_eq!(
            items16.iter().find(|i| i["id"] == "h_owner").unwrap()["hidden_reason"],
            "owner"
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "h_cmd").unwrap()["hidden_reason"],
            "command"
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "h_repl").unwrap()["hidden_reason"],
            "other"
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "h_canc").unwrap()["hidden_reason"],
            "cancelled"
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "h_other").unwrap()["hidden_reason"],
            "other"
        );
        // A cancelled plan the owner later hid is "owner"
        assert_eq!(
            items16.iter().find(|i| i["id"] == "h_canc_owner").unwrap()["hidden_reason"],
            "owner"
        );
        // hidden_reason is absent when item is not hidden
        assert!(
            items16
                .iter()
                .find(|i| i["id"] == "v_open")
                .unwrap()
                .get("hidden_reason")
                .is_none()
        );

        // Retired plan records are never shown.
        for plan in ["v_plan", "plan_null_start", "plan_midnight", "plan_same"] {
            assert!(items16.iter().all(|i| i["id"] != plan), "{plan}");
        }

        // kind mapping
        assert_eq!(
            items16.iter().find(|i| i["id"] == "v_open").unwrap()["kind"],
            "added"
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "v_detected").unwrap()["kind"],
            "detected"
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "v_other").unwrap()["kind"],
            "other"
        );

        // edits[].kind mapping on rec_edits
        let edits = items16.iter().find(|i| i["id"] == "rec_edits").unwrap()["edits"]
            .as_array()
            .unwrap();
        assert_eq!(edits[0]["kind"], "grew");
        assert_eq!(edits[1]["kind"], "other");
        assert_eq!(edits[2]["kind"], "other");
        assert_eq!(edits[3]["kind"], "other");
        assert_eq!(edits[4]["kind"], "owner_update");
        assert_eq!(edits[5]["kind"], "owner_hide");
        assert_eq!(edits[6]["kind"], "owner_unhide");
        assert_eq!(edits[7]["kind"], "command_update");
        assert_eq!(edits[8]["kind"], "command_hide");
        assert_eq!(edits[9]["kind"], "command_unhide");
        assert_eq!(edits[10]["kind"], "command_create");
        assert_eq!(edits[11]["kind"], "other");
        assert!(edits[12].get("cancelled").is_none());
        assert!(edits[13].get("cancelled").is_none());

        // edited_by_owner
        assert_eq!(
            items16.iter().find(|i| i["id"] == "rec_owner1").unwrap()["edited_by_owner"],
            false
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "rec_owner2").unwrap()["edited_by_owner"],
            false
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "rec_owner3").unwrap()["edited_by_owner"],
            false
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "rec_owner4").unwrap()["edited_by_owner"],
            true
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "rec_owner5").unwrap()["edited_by_owner"],
            true
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "rec_owner6").unwrap()["edited_by_owner"],
            true
        );
        assert_eq!(
            items16.iter().find(|i| i["id"] == "rec_owner7").unwrap()["edited_by_owner"],
            false
        );

        // Minute cases:
        let d_mid = items16.iter().find(|i| i["id"] == "det_midnight").unwrap();
        assert!(d_mid["end_min"].as_u64().unwrap() > 1440);

        let d_longer = items16.iter().find(|i| i["id"] == "det_longer").unwrap();
        assert_eq!(d_longer["start_min"], 600);
        assert_eq!(d_longer["end_min"], 660);

        let d_no_seg = items16.iter().find(|i| i["id"] == "det_no_seg").unwrap();
        assert!(d_no_seg["start_min"].is_null());
        assert!(d_no_seg["end_min"].is_null());

        // summary and people
        let sp = items16
            .iter()
            .find(|i| i["id"] == "story_and_people")
            .unwrap();
        assert_eq!(sp["summary"], "Discussed quarterly roadmap");
        assert_eq!(sp["people"], serde_json::json!(["Carol", "Heidi", "Henry"]));
        let people_list = sp["people"].as_array().unwrap();
        assert!(!people_list.contains(&serde_json::json!("Dave")));
        assert!(!people_list.contains(&serde_json::json!("Mallory")));
        assert!(!people_list.contains(&serde_json::json!("Victor")));

        // Empty day and ?facet= of an undeclared name return empty items, every declared facet at count 0, hidden_count 0
        let (status_emp, res_emp) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260717/view?facet=undeclared",
            None,
        )
        .await;
        assert_eq!(status_emp, StatusCode::OK);
        assert_eq!(res_emp["items"].as_array().unwrap().len(), 0);
        assert_eq!(res_emp["hidden_count"], 0);
        let emp_facets = res_emp["facets"].as_array().unwrap();
        for f in emp_facets {
            assert_eq!(f["count"], 0);
        }

        // An invalid day (2026-09-01, not eight digits) returns 404 with error invalid_day
        let (status_inv, res_inv) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/2026-09-01/view",
            None,
        )
        .await;
        assert_eq!(status_inv, StatusCode::NOT_FOUND);
        assert_eq!(res_inv["reason_code"], "invalid_day");
        assert_eq!(res_inv["detail"], "Day not found");
        assert_eq!(res_inv["error"], "that day couldn't be used.");
    }

    #[tokio::test]
    async fn activities_index_and_stats_contract() {
        let root = tempfile::Builder::new().tempdir_in("/var/tmp").unwrap();
        write(
            &root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1767225600}}"#,
        );

        // Empty journal index and stats
        let (status_emp_idx, res_emp_idx) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/index",
            None,
        )
        .await;
        assert_eq!(status_emp_idx, StatusCode::OK);
        assert_eq!(
            res_emp_idx,
            serde_json::json!({"coverage": null, "months": {}})
        );

        let (status_emp_st, res_emp_st) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/stats/202603",
            None,
        )
        .await;
        assert_eq!(status_emp_st, StatusCode::OK);
        assert_eq!(res_emp_st, serde_json::json!({}));

        // Invalid month 2026-09 returns 400 invalid_month
        let (status_inv_m, res_inv_m) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/stats/2026-09",
            None,
        )
        .await;
        assert_eq!(status_inv_m, StatusCode::BAD_REQUEST);
        assert_eq!(res_inv_m["reason_code"], "invalid_month");
        assert_eq!(res_inv_m["detail"], "Invalid month format, expected YYYYMM");

        // Six-digit 202613 is 200 and {}
        let (status_13, res_13) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/stats/202613",
            None,
        )
        .await;
        assert_eq!(status_13, StatusCode::OK);
        assert_eq!(res_13, serde_json::json!({}));

        // Now populate facets work and quiet (muted)
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root.path(), "quiet", "Quiet", "", "", "", None)
            .unwrap();
        write(
            &root.path().join("facets/quiet/facet.json"),
            r#"{"name":"Quiet","muted":true}"#,
        );

        // Non-day files in activities directory
        write(
            &root.path().join("facets/work/activities/activities.jsonl"),
            "{\"id\":\"act\"}\n",
        );
        write(
            &root.path().join("facets/work/activities/not_a_day.txt"),
            "not a day\n",
        );
        write(&root.path().join("facets/work/activities/.lock"), "");

        // 20260301: 1 visible, 1 hidden -> visible count 1
        let w_0301 = r#"{"id":"w1","hidden":false,"source":"user"}
{"id":"w2","hidden":true,"source":"user"}"#;
        write(
            &root.path().join("facets/work/activities/20260301.jsonl"),
            w_0301,
        );

        // 20260302: 1 hidden -> visible count 0 -> absent
        let w_0302 = r#"{"id":"w3","hidden":true,"source":"user"}"#;
        write(
            &root.path().join("facets/work/activities/20260302.jsonl"),
            w_0302,
        );

        // 20260405: 2 visible
        let w_0405 = r#"{"id":"w4","hidden":false,"source":"user"}
{"id":"w5","hidden":false,"source":"user"}"#;
        write(
            &root.path().join("facets/work/activities/20260405.jsonl"),
            w_0405,
        );

        // Future day 20990115: only a retired plan, so no activities
        let w_future = r#"{"id":"plan_future","hidden":false,"source":"anticipated","start":"10:00:00","end":"11:00:00"}"#;
        write(
            &root.path().join("facets/work/activities/20990115.jsonl"),
            w_future,
        );

        // Under quiet: 20260301 has 1 visible, 20260303 has 3 visible
        let q_0301 = r#"{"id":"q1","hidden":false,"source":"user"}"#;
        write(
            &root.path().join("facets/quiet/activities/20260301.jsonl"),
            q_0301,
        );
        let q_0303 = r#"{"id":"q2","hidden":false,"source":"user"}
{"id":"q3","hidden":false,"source":"user"}
{"id":"q4","hidden":false,"source":"user"}"#;
        write(
            &root.path().join("facets/quiet/activities/20260303.jsonl"),
            q_0303,
        );

        // Unscoped index:
        let (status_idx, res_idx) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/index",
            None,
        )
        .await;
        assert_eq!(status_idx, StatusCode::OK);
        assert!(res_idx.get("coverage").is_some());
        assert!(res_idx.get("months").is_some());
        let months = res_idx["months"].as_object().unwrap();
        // months keys are only YYYYMM
        for k in months.keys() {
            assert_eq!(k.len(), 6);
            assert!(k.chars().all(|c| c.is_ascii_digit()));
        }
        // Unscoped omits muted facet quiet
        assert!(months.contains_key("202603"));
        assert!(months.contains_key("202604"));
        assert!(!months.contains_key("209901"));

        // Unscoped stats for 202603: {YYYYMMDD: count} and nothing else
        let (status_st, res_st) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/stats/202603",
            None,
        )
        .await;
        assert_eq!(status_st, StatusCode::OK);
        assert_eq!(res_st, serde_json::json!({"20260301": 1}));

        // ?facet= limits both payloads to that facet, including muted facet
        let (status_q_st, res_q_st) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/stats/202603?facet=quiet",
            None,
        )
        .await;
        assert_eq!(status_q_st, StatusCode::OK);
        assert_eq!(res_q_st, serde_json::json!({"20260301": 1, "20260303": 3}));

        let (status_q_idx, res_q_idx) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/index?facet=quiet",
            None,
        )
        .await;
        assert_eq!(status_q_idx, StatusCode::OK);
        let q_months = res_q_idx["months"].as_object().unwrap();
        assert!(q_months.contains_key("202603"));
        assert!(!q_months.contains_key("202604"));
    }

    #[tokio::test]
    async fn activities_owner_marker_actor_and_audit_log() {
        let root = tempfile::Builder::new().tempdir_in("/var/tmp").unwrap();
        write(
            &root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1767225600}}"#,
        );
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();

        // Seed record 1: id rec_owner
        let seed1 = r#"{"id":"rec_owner","activity":"meeting","title":"Seed Owner","description":"","details":"","segments":[],"active_entities":[],"created_at":1767225600000,"source":"user","hidden":false,"edits":[]}"#;
        write(
            &root.path().join("facets/work/activities/20260510.jsonl"),
            &format!("{seed1}\n"),
        );

        // Helper to send request with x-solstone-actor header
        let send_with_marker = |method: &'static str,
                                uri: String,
                                actor: Option<&'static str>,
                                body: Option<Value>| {
            let app = gated(root.path(), fixed_clock());
            async move {
                let mut req = Request::builder().method(method).uri(uri);
                if let Some(a) = actor {
                    req = req.header("x-solstone-actor", a);
                }
                if body.is_some() {
                    req = req.header(header::CONTENT_TYPE, "application/json");
                }
                let body_bytes = body
                    .map(|b| Body::from(serde_json::to_vec(&b).unwrap()))
                    .unwrap_or_else(Body::empty);
                let res = app.oneshot(req.body(body_bytes).unwrap()).await.unwrap();
                let status = res.status();
                let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
                let val: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                (status, val)
            }
        };

        // 1. With X-Solstone-Actor: owner
        let (status, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/record/rec_owner/update?facet=work".into(),
            Some("owner"),
            Some(serde_json::json!({"patch":{"title":"Updated Owner"}})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["record"]["edits"][0]["actor"], "owner:update");

        let (status, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/record/rec_owner/mute?facet=work".into(),
            Some("owner"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["record"]["edits"][1]["actor"], "owner:mute");

        let (status, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/record/rec_owner/unmute?facet=work".into(),
            Some("owner"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["record"]["edits"][2]["actor"], "owner:unmute");

        // Action log check for owner calls: source "app", actor "activities"
        let logs_raw =
            std::fs::read_to_string(root.path().join("facets/work/logs/20260510.jsonl")).unwrap();
        let log_lines: Vec<Value> = logs_raw
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(log_lines.len(), 3);
        for entry in &log_lines[0..3] {
            assert_eq!(entry["source"], "app");
            assert_eq!(entry["actor"], "activities");
        }

        // 2. The same three routes with no header on a different record store cli:update, cli:mute, cli:unmute
        let seed2 = r#"{"id":"rec_cli","activity":"meeting","title":"Seed Cli","description":"","details":"","segments":[],"active_entities":[],"created_at":1767225600000,"source":"user","hidden":false,"edits":[]}"#;
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "work",
            "20260510",
            serde_json::from_str(seed2).unwrap(),
        )
        .unwrap();

        let (status, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/record/rec_cli/update?facet=work".into(),
            None,
            Some(serde_json::json!({"patch":{"title":"Updated Cli"}})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["record"]["edits"][0]["actor"], "cli:update");

        let (status, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/record/rec_cli/mute?facet=work".into(),
            None,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["record"]["edits"][1]["actor"], "cli:mute");

        let (status, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/record/rec_cli/unmute?facet=work".into(),
            None,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["record"]["edits"][2]["actor"], "cli:unmute");

        let logs_raw2 =
            std::fs::read_to_string(root.path().join("facets/work/logs/20260510.jsonl")).unwrap();
        let log_lines2: Vec<Value> = logs_raw2
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(log_lines2.len(), 6);
        for entry in &log_lines2[3..6] {
            assert_eq!(entry["source"], "call");
            assert_eq!(entry["actor"], "agent");
        }

        // 3. Create with header still stores cli:create and logs source "call", actor "agent"
        let (status, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/records?facet=work".into(),
            Some("owner"),
            Some(serde_json::json!({"title":"Created With Header","activity":"meeting"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["record"]["edits"][0]["actor"], "cli:create");

        let logs_raw3 =
            std::fs::read_to_string(root.path().join("facets/work/logs/20260510.jsonl")).unwrap();
        let log_lines3: Vec<Value> = logs_raw3
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(log_lines3.len(), 7);
        assert_eq!(log_lines3[6]["source"], "call");
        assert_eq!(log_lines3[6]["actor"], "agent");

        // 4. Header value owner:update or Owner is the command path (cli:*)
        let seed3 = r#"{"id":"rec_bad_actor1","activity":"meeting","title":"Seed Bad 1","description":"","details":"","segments":[],"active_entities":[],"created_at":1767225600000,"source":"user","hidden":false,"edits":[]}"#;
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "work",
            "20260510",
            serde_json::from_str(seed3).unwrap(),
        )
        .unwrap();
        let (_, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/record/rec_bad_actor1/update?facet=work".into(),
            Some("owner:update"),
            Some(serde_json::json!({"patch":{"title":"Updated Bad 1"}})),
        )
        .await;
        assert_eq!(res["record"]["edits"][0]["actor"], "cli:update");

        let seed4 = r#"{"id":"rec_bad_actor2","activity":"meeting","title":"Seed Bad 2","description":"","details":"","segments":[],"active_entities":[],"created_at":1767225600000,"source":"user","hidden":false,"edits":[]}"#;
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "work",
            "20260510",
            serde_json::from_str(seed4).unwrap(),
        )
        .unwrap();
        let (_, res) = send_with_marker(
            "POST",
            "/app/activities/api/day/20260510/record/rec_bad_actor2/update?facet=work".into(),
            Some("Owner"),
            Some(serde_json::json!({"patch":{"title":"Updated Bad 2"}})),
        )
        .await;
        assert_eq!(res["record"]["edits"][0]["actor"], "cli:update");
    }

    #[tokio::test]
    async fn activities_workspace_asset_contains_owner_constants() {
        let res = crate::assets::activities_workspace();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        let body_str = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(body_str.contains(ACTOR_HEADER));
        assert!(body_str.contains(ACTOR_OWNER));
    }

    #[tokio::test]
    async fn activities_today_redirect_preserves_query_and_uses_injected_clock() {
        let root = phase_root("established_empty");
        let dt = solstone_core_time::parse_rfc3339("2026-10-15T23:30:00-07:00").unwrap();
        let clock = Clock::new(move || dt.clone());
        let app = gated(root.path(), clock);

        // 302 redirect with query preserved
        let req = Request::builder()
            .method("GET")
            .uri("/app/activities/?facet=work")
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::FOUND);
        assert_eq!(
            res.headers().get(header::LOCATION).unwrap(),
            "/app/activities/20261015?facet=work"
        );

        // 302 redirect without query
        let req2 = Request::builder()
            .method("GET")
            .uri("/app/activities/")
            .body(Body::empty())
            .unwrap();
        let res2 = app.clone().oneshot(req2).await.unwrap();
        assert_eq!(res2.status(), StatusCode::FOUND);
        assert_eq!(
            res2.headers().get(header::LOCATION).unwrap(),
            "/app/activities/20261015"
        );

        // Shell route on valid day returns 200 shell
        let req3 = Request::builder()
            .method("GET")
            .uri("/app/activities/20261015")
            .body(Body::empty())
            .unwrap();
        let res3 = app.clone().oneshot(req3).await.unwrap();
        assert_eq!(res3.status(), StatusCode::OK);

        // Shell route on invalid day returns 404
        let req4 = Request::builder()
            .method("GET")
            .uri("/app/activities/notaday")
            .body(Body::empty())
            .unwrap();
        let res4 = app.clone().oneshot(req4).await.unwrap();
        assert_eq!(res4.status(), StatusCode::NOT_FOUND);
        let bytes4 = to_bytes(res4.into_body(), usize::MAX).await.unwrap();
        let body4: Value = serde_json::from_slice(&bytes4).unwrap();
        assert_eq!(body4["reason_code"], "invalid_day");

        // Workspace route returns 200 and contains data-date-nav-keep-search
        let req5 = Request::builder()
            .method("GET")
            .uri("/app/activities/workspace")
            .body(Body::empty())
            .unwrap();
        let res5 = app.oneshot(req5).await.unwrap();
        assert_eq!(res5.status(), StatusCode::OK);
        let bytes5 = to_bytes(res5.into_body(), usize::MAX).await.unwrap();
        let body5 = String::from_utf8(bytes5.to_vec()).unwrap();
        assert!(body5.contains("data-date-nav-keep-search"));
    }

    #[tokio::test]
    async fn experiences_workspace_opened_as_a_page_goes_to_the_experiences_page() {
        let root = phase_root("established_empty");
        let app = gated(root.path(), fixed_clock());
        let get = |navigate: bool| {
            let mut request = Request::builder()
                .method("GET")
                .uri("/app/experiences/workspace");
            if navigate {
                request = request.header("sec-fetch-mode", "navigate");
            }
            request.body(Body::empty()).unwrap()
        };

        let page = app.clone().oneshot(get(true)).await.unwrap();
        let status = page.status();
        assert!(status.is_redirection(), "{status}");
        // A remembered redirect would also send the shell's fetch away.
        let permanent = [
            StatusCode::MOVED_PERMANENTLY,
            StatusCode::PERMANENT_REDIRECT,
        ];
        assert!(!permanent.contains(&status), "{status}");
        assert_eq!(page.headers()[header::LOCATION], "/app/experiences/");

        let fragment = app.oneshot(get(false)).await.unwrap();
        assert_eq!(fragment.status(), StatusCode::OK);
        let served = to_bytes(fragment.into_body(), usize::MAX).await.unwrap();
        let embedded = to_bytes(
            crate::assets::experiences_workspace().into_body(),
            usize::MAX,
        )
        .await
        .unwrap();
        assert_eq!(served, embedded, "the shell still gets the fragment");
    }

    #[tokio::test]
    async fn activities_view_facets_carry_title_color_and_muted() {
        let root = tempfile::Builder::new().tempdir_in("/var/tmp").unwrap();
        write(
            &root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1767225600}}"#,
        );
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "#123456", "", None)
            .unwrap();
        write(
            &root.path().join("facets/untitled/facet.json"),
            r#"{"title":"","color":""}"#,
        );
        write(
            &root.path().join("facets/quiet/facet.json"),
            r##"{"title":"Quiet","color":"#abcdef","muted":true,"id":"not-well-formed"}"##,
        );
        let seed = |id: &str| {
            format!(
                r#"{{"id":"{id}","activity":"meeting","title":"t","description":"","details":"","segments":[],"active_entities":[],"created_at":1767225600000,"source":"user","hidden":false,"edits":[]}}"#
            )
        };
        write(
            &root.path().join("facets/quiet/activities/20260510.jsonl"),
            &format!("{}\n", seed("quiet_one")),
        );
        write(
            &root.path().join("facets/work/activities/20260510.jsonl"),
            &format!("{}\n", seed("work_one")),
        );

        let (status, res) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260510/view",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let facets = res["facets"].as_array().expect("facets array");
        let entry = |name: &str| {
            facets
                .iter()
                .find(|f| f["name"] == name)
                .unwrap_or_else(|| panic!("{name} listed"))
                .clone()
        };
        let work = entry("work");
        assert_eq!(work["title"], "Work");
        assert_eq!(work["color"], "#123456");
        assert_eq!(work["muted"], false);
        assert_eq!(entry("untitled")["title"], "untitled");
        let quiet = entry("quiet");
        assert_eq!(quiet["muted"], true);
        assert_eq!(quiet["count"], 1);
        let ids: Vec<&str> = res["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, vec!["work_one"]);
        assert_eq!(res["hidden_count"], 0);

        let (_, stats) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/stats/202605",
            None,
        )
        .await;
        assert_eq!(stats["20260510"], 1);
    }

    #[tokio::test]
    async fn activities_edit_ordering_on_owner_muted_record() {
        let root = tempfile::Builder::new().tempdir_in("/var/tmp").unwrap();
        write(
            &root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1767225600}}"#,
        );
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();

        let seed = r#"{"id":"rec_muted_order","activity":"meeting","title":"Seed Muted Order","description":"","details":"","segments":[],"active_entities":[],"created_at":1767225600000,"source":"user","hidden":false,"edits":[]}"#;
        write(
            &root.path().join("facets/work/activities/20260510.jsonl"),
            &format!("{seed}\n"),
        );

        // 1. Mute as owner
        let app = gated(root.path(), fixed_clock());
        let req = Request::builder()
            .method("POST")
            .uri("/app/activities/api/day/20260510/record/rec_muted_order/mute?facet=work")
            .header(ACTOR_HEADER, ACTOR_OWNER)
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // 2. Append schedule cancellation edit (fields: ["cancelled"])
        let day_file = root.path().join("facets/work/activities/20260510.jsonl");
        let raw = std::fs::read_to_string(&day_file).unwrap();
        let mut rec: Value = serde_json::from_str(raw.trim()).unwrap();
        rec["cancelled"] = json!(true);
        rec["edits"].as_array_mut().unwrap().push(json!({
            "timestamp": "2026-05-10T12:00:00Z",
            "actor": "schedule",
            "fields": ["cancelled"],
            "note": "cancelled"
        }));
        write(
            &day_file,
            &format!("{}\n", serde_json::to_string(&rec).unwrap()),
        );

        // View with include_hidden=1: hidden is true, hidden_reason is "owner"
        let (status, res) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260510/view?include_hidden=1",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let items = res["items"].as_array().unwrap();
        let item = items.iter().find(|i| i["id"] == "rec_muted_order").unwrap();
        assert_eq!(item["hidden"], true);
        assert_eq!(item["hidden_reason"], "owner");
        assert_eq!(item["cancelled"], true);

        // 3. Append schedule un-cancellation edit
        let raw2 = std::fs::read_to_string(&day_file).unwrap();
        let mut rec2: Value = serde_json::from_str(raw2.trim()).unwrap();
        rec2["cancelled"] = json!(false);
        rec2["edits"].as_array_mut().unwrap().push(json!({
            "timestamp": "2026-05-10T13:00:00Z",
            "actor": "schedule",
            "fields": ["cancelled"],
            "note": "uncancelled"
        }));
        write(
            &day_file,
            &format!("{}\n", serde_json::to_string(&rec2).unwrap()),
        );

        // View again: hidden is still true, hidden_reason is still "owner", cancelled is false
        let (status2, res2) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            "/app/activities/api/day/20260510/view?include_hidden=1",
            None,
        )
        .await;
        assert_eq!(status2, StatusCode::OK);
        let items2 = res2["items"].as_array().unwrap();
        let item2 = items2
            .iter()
            .find(|i| i["id"] == "rec_muted_order")
            .unwrap();
        assert_eq!(item2["hidden"], true);
        assert_eq!(item2["hidden_reason"], "owner");
        assert_eq!(item2["cancelled"], false);
    }

    const CORRECTED_DAY: &str = "20260510";

    fn corrected_journal() -> tempfile::TempDir {
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let seed = json!({"id":"rec","activity":"meeting","title":"Seed","description":"seen","segments":[],"source":"user","edits":[]});
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "work",
            CORRECTED_DAY,
            seed.as_object().unwrap().clone(),
        )
        .unwrap();
        root
    }

    async fn as_actor(
        root: &Path,
        path: &str,
        actor: Option<&str>,
        body: Value,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method("POST")
            .uri(format!(
                "/app/activities/api/day/{CORRECTED_DAY}/record/rec/{path}?facet=work"
            ))
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(actor) = actor {
            request = request.header(ACTOR_HEADER, actor);
        }
        let response = gated(root, fixed_clock())
            .oneshot(
                request
                    .body(Body::from(serde_json::to_vec(&body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn owner_patch(root: &Path, patch: Value) -> (StatusCode, Value) {
        as_actor(root, "update", Some(ACTOR_OWNER), json!({ "patch": patch })).await
    }

    fn asks(root: &Path) -> Vec<solstone_core_system::owner_ask::OwnerAsk> {
        let mut asks = solstone_core_system::owner_ask::read(root)
            .unwrap()
            .into_values()
            .collect::<Vec<_>>();
        asks.sort_by_key(|ask| ask.created_at_ms);
        asks
    }

    fn day_bytes(root: &Path) -> Vec<u8> {
        std::fs::read(root.join(format!("facets/work/activities/{CORRECTED_DAY}.jsonl"))).unwrap()
    }

    const BODY_DAY: &str = "20261010";

    /// A watch run and a third-party app's run of it, each with its record.
    fn body_journal() -> tempfile::TempDir {
        use solstone_core_format::content::body_records::{
            BodyRow, RowKind, encode_rows, recorder_id,
        };
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "body", "Body", "", "", "", None).unwrap();
        // The owner's clock, so beside lines don't depend on the host's zone.
        let config = root.path().join("config/journal.json");
        let mut settings: Value = std::fs::read_to_string(&config)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_else(|| json!({}));
        settings["identity"]["timezone"] = json!("America/Denver");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        std::fs::write(&config, settings.to_string()).unwrap();
        std::fs::create_dir_all(root.path().join("imports")).unwrap();
        std::fs::write(
            root.path().join("imports/.apple_health-zone.json"),
            r#"{"zone":"America/Denver"}"#,
        )
        .unwrap();
        for (id, by, key, start, end) in [
            ("w", "Synthetic Watch", "070000_3600", "07:00", "07:40"),
            ("x", "Synthetic App", "070000_300", "07:01", "07:41"),
        ] {
            let mut row = BodyRow::new(
                RowKind::Experience,
                id.to_owned(),
                "apple_health",
                "HKWorkoutActivityTypeRunning",
                "Running".to_owned(),
            );
            row.experience = Some("workout".to_owned());
            row.start = Some(format!("2026-10-10 {start}:00 -0600"));
            row.end = Some(format!("2026-10-10 {end}:00 -0600"));
            row.by = Some(by.to_owned());
            let dir = root
                .path()
                .join(format!("chronicle/{BODY_DAY}/import.apple_health/{key}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("body.jsonl"),
                encode_rows(std::slice::from_ref(&row)),
            )
            .unwrap();
            let record = json!({
                "id": format!("body_{id}"), "source": "body", "activity": "workout",
                "account": {"key": format!("import.apple_health\u{1f}{id}"), "start": row.start,
                    "end": row.end, "type": "running",
                    "recorder": recorder_id("import.apple_health", row.by.as_deref())},
            });
            let _ = solstone_core_facets::append_activity_record(
                root.path(),
                "body",
                BODY_DAY,
                record.as_object().unwrap().clone(),
            )
            .unwrap();
        }
        root
    }

    async fn body_call(
        root: &Path,
        path: &str,
        actor: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(if body.is_some() { "POST" } else { "GET" })
            .uri(format!("/app/activities/api/day/{BODY_DAY}/{path}"))
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(actor) = actor {
            request = request.header(ACTOR_HEADER, actor);
        }
        let body = body.map_or_else(Body::empty, |body| {
            Body::from(serde_json::to_vec(&body).unwrap())
        });
        let response = gated(root, fixed_clock())
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    fn hide_body_days(root: &Path, days: &[&str]) {
        let path = solstone_core_format::content::body_hidden_days::hidden_days_path(root);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            path,
            solstone_core_format::content::body_hidden_days::hidden_days_bytes(
                &days.iter().map(|day| (*day).to_owned()).collect(),
            ),
        )
        .unwrap();
    }

    fn body_item(view: &Value) -> Option<Value> {
        view["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["source"] == "body")
            .cloned()
    }

    #[tokio::test]
    async fn a_body_record_is_drawn_by_its_name_and_its_times() {
        let root = body_journal();
        let (_, view) = body_call(root.path(), "view", None, None).await;
        let item = body_item(&view).unwrap_or_else(|| panic!("{view}"));
        assert!(
            item["title"]
                .as_str()
                .is_some_and(|title| !title.is_empty()),
            "{item}"
        );
        assert_eq!(item["activity_label"], "workout", "{item}");
        assert_eq!(item["effective_stream"], "", "{item}");
        let (start, end) = (item["start_min"].as_i64(), item["end_min"].as_i64());
        assert!(
            start.is_some() && end >= start && item["start"].is_string(),
            "{item}"
        );
    }

    #[tokio::test]
    async fn a_body_record_says_whether_its_day_or_itself_is_hidden() {
        let root = body_journal();
        hide_body_days(root.path(), &[BODY_DAY]);
        let (_, view) = body_call(root.path(), "view", None, None).await;
        assert!(body_item(&view).is_none(), "{view}");
        assert_eq!(view["hidden_count"], 1, "{view}");
        let (_, view) = body_call(root.path(), "view?include_hidden=1", None, None).await;
        let item = body_item(&view).unwrap_or_else(|| panic!("{view}"));
        assert_eq!(
            (&item["hidden"], &item["hidden_day"], &item["hidden_self"]),
            (&json!(true), &json!(true), &json!(false)),
            "{item}"
        );
        assert_eq!(item["day"], BODY_DAY);

        // Hidden both ways.
        let (status, _) = body_call(
            root.path(),
            "record/body_w/mute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (_, view) = body_call(root.path(), "view?include_hidden=1", None, None).await;
        let item = body_item(&view).unwrap();
        assert_eq!(
            (&item["hidden_day"], &item["hidden_self"]),
            (&json!(true), &json!(true))
        );

        // The day shown again, the owner's own hide stays.
        hide_body_days(root.path(), &[]);
        let (_, view) = body_call(root.path(), "view?include_hidden=1", None, None).await;
        let item = body_item(&view).unwrap();
        assert_eq!(
            (&item["hidden"], &item["hidden_day"], &item["hidden_self"]),
            (&json!(true), &json!(false), &json!(true))
        );

        // While which days are hidden can't be read, the owner's view shows it.
        let fresh = body_journal();
        std::fs::create_dir_all(
            solstone_core_format::content::body_hidden_days::hidden_days_path(fresh.path())
                .parent()
                .unwrap(),
        )
        .unwrap();
        std::fs::write(
            solstone_core_format::content::body_hidden_days::hidden_days_path(fresh.path()),
            "{ damaged",
        )
        .unwrap();
        let (_, view) = body_call(fresh.path(), "view", None, None).await;
        let item = body_item(&view).unwrap_or_else(|| panic!("{view}"));
        assert_eq!(item["hidden"], false, "{item}");
    }

    /// Every indexed entry of the journal holding `word`.
    fn found(root: &Path, word: &str) -> Vec<String> {
        let conn = solstone_core_indexer_store::open_index_reader(root).unwrap();
        let mut statement = conn
            .prepare(
                "SELECT path FROM chunks WHERE chunks MATCH ? AND path NOT LIKE 'entity_search:%'",
            )
            .unwrap();
        statement
            .query_map([word], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// A third recorder's account of the same run, with no words.
    fn join_third_account(root: &Path) {
        use solstone_core_format::content::body_records::{
            BodyRow, RowKind, encode_rows, recorder_id,
        };
        let mut row = BodyRow::new(
            RowKind::Experience,
            "y".to_owned(),
            "apple_health",
            "HKWorkoutActivityTypeRunning",
            "Running".to_owned(),
        );
        row.experience = Some("workout".to_owned());
        row.start = Some("2026-10-10 07:00:30 -0600".to_owned());
        row.end = Some("2026-10-10 07:40:30 -0600".to_owned());
        row.by = Some("Synthetic Ring".to_owned());
        let dir = root.join(format!(
            "chronicle/{BODY_DAY}/import.apple_health/070000_3601"
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("body.jsonl"),
            encode_rows(std::slice::from_ref(&row)),
        )
        .unwrap();
        let record = json!({
            "id": "body_y", "source": "body", "activity": "workout",
            "account": {"key": "import.apple_health\u{1f}y", "start": row.start,
                "end": row.end, "type": "running",
                "recorder": recorder_id("import.apple_health", row.by.as_deref())},
        });
        let _ = solstone_core_facets::append_activity_record(
            root,
            "body",
            BODY_DAY,
            record.as_object().unwrap().clone(),
        )
        .unwrap();
    }

    #[tokio::test]
    async fn titling_a_record_that_joined_a_hidden_group_hides_it_in_the_same_write() {
        let root = body_journal();
        let (status, _) = body_call(
            root.path(),
            "record/body_x/mute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        // A new account joins the hidden group later, with no words of its own.
        join_third_account(root.path());
        let members = solstone_core_location::body_records::owner_group(
            root.path(),
            "body",
            BODY_DAY,
            "body_y",
        )
        .unwrap();
        assert_eq!(members.len(), 3, "it joins the group");
        solstone_core_indexer_store::scan::scan_journal(root.path(), true).unwrap();

        let (status, record) = body_call(
            root.path(),
            "record/body_y/update?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({"patch": {"title": "Zebrafinch loop"}})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{record}");
        let stored = solstone_core_location::body_records::stored_body_records(
            root.path(),
            "body",
            BODY_DAY,
        )
        .unwrap();
        let titled = stored.iter().find(|record| record.id == "body_y").unwrap();
        assert!(titled.hidden, "hidden with its group");
        assert_eq!(titled.owner["title"], "Zebrafinch loop");
        // One write: the words and the hide are one edit, the owner's.
        let raw = std::fs::read_to_string(
            root.path()
                .join(format!("facets/body/activities/{BODY_DAY}.jsonl")),
        )
        .unwrap();
        let line: Value = raw
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .find(|line| line["id"] == "body_y")
            .unwrap();
        let edits = line["edits"].as_array().unwrap();
        assert_eq!(edits.len(), 1, "{line}");
        assert_eq!(edits[0]["actor"], "owner:update");
        assert_eq!(edits[0]["fields"], json!(["title", "hidden"]));

        solstone_core_indexer_store::todo::drain_now(root.path()).unwrap();
        assert!(found(root.path(), "Zebrafinch").is_empty());
        solstone_core_indexer_store::scan::scan_journal(root.path(), true).unwrap();
        assert!(found(root.path(), "Zebrafinch").is_empty());
    }

    #[tokio::test]
    async fn titling_a_record_in_a_group_nobody_hid_leaves_it_shown_and_found() {
        let root = body_journal();
        join_third_account(root.path());
        let (status, record) = body_call(
            root.path(),
            "record/body_y/update?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({"patch": {"title": "Zebrafinch loop"}})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{record}");
        let stored = solstone_core_location::body_records::stored_body_records(
            root.path(),
            "body",
            BODY_DAY,
        )
        .unwrap();
        assert!(
            !stored
                .iter()
                .find(|record| record.id == "body_y")
                .unwrap()
                .hidden
        );
        solstone_core_indexer_store::scan::scan_journal(root.path(), true).unwrap();
        assert_eq!(found(root.path(), "Zebrafinch").len(), 1);
    }

    #[tokio::test]
    async fn the_day_view_puts_a_capture_activity_and_a_body_run_beside_each_other() {
        let root = body_journal();
        std::fs::create_dir_all(
            root.path()
                .join(format!("chronicle/{BODY_DAY}/phone/070500_300")),
        )
        .unwrap();
        let capture = json!({"id":"run_070500_300","activity":"running","title":"Morning loop","segments":["070500_300"],"source":"user"});
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "body",
            BODY_DAY,
            capture.as_object().unwrap().clone(),
        )
        .unwrap();
        let (_, view) = body_call(root.path(), "view", None, None).await;
        let items = view["items"].as_array().unwrap();
        let by_source = |source: &str| {
            items
                .iter()
                .find(|item| item["source"] == source)
                .unwrap_or_else(|| panic!("{source}: {view}"))
        };
        assert_eq!(by_source("user")["beside"][0]["kind"], "workout", "{view}");
        assert_eq!(
            by_source("body")["beside"][0]["title"],
            "Morning loop",
            "{view}"
        );
    }

    #[tokio::test]
    async fn a_removed_workout_sits_beside_nothing() {
        let root = body_journal();
        std::fs::create_dir_all(
            root.path()
                .join(format!("chronicle/{BODY_DAY}/phone/070500_300")),
        )
        .unwrap();
        let capture = json!({"id":"run_070500_300","activity":"running","title":"Morning loop","segments":["070500_300"],"source":"user"});
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "body",
            BODY_DAY,
            capture.as_object().unwrap().clone(),
        )
        .unwrap();
        // The owner deletes both accounts' windows.
        for key in ["070000_3600", "070000_300"] {
            let dir = root
                .path()
                .join(format!("chronicle/{BODY_DAY}/import.apple_health/{key}"));
            std::fs::remove_file(dir.join("body.jsonl")).unwrap();
            std::fs::write(
                dir.join("tombstone.json"),
                r#"{"reason":"owner_segment_delete","manifest":["body.jsonl"]}"#,
            )
            .unwrap();
        }
        let (_, view) = body_call(root.path(), "view", None, None).await;
        let items = view["items"].as_array().unwrap();
        let capture = items
            .iter()
            .find(|item| item["source"] == "user")
            .unwrap_or_else(|| panic!("{view}"));
        assert!(capture.get("beside").is_none(), "{view}");
        let body = items
            .iter()
            .find(|item| item["source"] == "body")
            .unwrap_or_else(|| panic!("{view}"));
        assert_eq!(body["accounts"][0]["state"], "removed_by_you", "{view}");
        // Nor does it list the capture: beside lines go both ways or not at all.
        assert!(body.get("beside").is_none(), "{view}");
    }

    #[tokio::test]
    async fn beside_lines_go_by_the_end_a_window_says_now() {
        use solstone_core_format::content::body_records::{BodyRow, RowKind, encode_rows};
        let root = body_journal();
        // A later export says the watch's run went on to 08:30; its record
        // still holds 07:40.
        let mut row = BodyRow::new(
            RowKind::Experience,
            "w".to_owned(),
            "apple_health",
            "HKWorkoutActivityTypeRunning",
            "Running".to_owned(),
        );
        row.experience = Some("workout".to_owned());
        row.start = Some("2026-10-10 07:00:00 -0600".to_owned());
        row.end = Some("2026-10-10 08:30:00 -0600".to_owned());
        row.by = Some("Synthetic Watch".to_owned());
        std::fs::write(
            root.path().join(format!(
                "chronicle/{BODY_DAY}/import.apple_health/070000_3600/body.jsonl"
            )),
            encode_rows(std::slice::from_ref(&row)),
        )
        .unwrap();
        std::fs::create_dir_all(
            root.path()
                .join(format!("chronicle/{BODY_DAY}/phone/080500_300")),
        )
        .unwrap();
        let capture = json!({"id":"walk_080500_300","activity":"walking","title":"Cool-down","segments":["080500_300"],"source":"user"});
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "body",
            BODY_DAY,
            capture.as_object().unwrap().clone(),
        )
        .unwrap();
        let (_, view) = body_call(root.path(), "view", None, None).await;
        let items = view["items"].as_array().unwrap();
        let by_source = |source: &str| {
            items
                .iter()
                .find(|item| item["source"] == source)
                .unwrap_or_else(|| panic!("{source}: {view}"))
        };
        assert_eq!(by_source("user")["beside"][0]["kind"], "workout", "{view}");
        assert_eq!(
            by_source("body")["beside"][0]["title"],
            "Cool-down",
            "{view}"
        );
    }

    #[tokio::test]
    async fn a_night_and_the_next_mornings_activity_sit_beside_each_other_across_midnight() {
        use solstone_core_format::content::body_records::{
            BodyRow, RowKind, encode_rows, recorder_id,
        };
        let root = body_journal();
        let mut night = BodyRow::new(
            RowKind::Experience,
            "n1".to_owned(),
            "apple_health",
            "HKCategoryTypeIdentifierSleepAnalysis",
            "Sleep".to_owned(),
        );
        night.experience = Some("sleep".to_owned());
        night.start = Some("2026-10-10 22:10:00 -0600".to_owned());
        night.end = Some("2026-10-11 06:20:00 -0600".to_owned());
        night.by = Some("Synthetic Watch".to_owned());
        let dir = root.path().join(format!(
            "chronicle/{BODY_DAY}/import.apple_health/220000_3600"
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("body.jsonl"),
            encode_rows(std::slice::from_ref(&night)),
        )
        .unwrap();
        let record = json!({"id":"body_n1","source":"body","activity":"sleep",
            "account":{"key":"import.apple_health\u{1f}n1","start":night.start,"end":night.end,
                "recorder":recorder_id("import.apple_health", night.by.as_deref())}});
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "body",
            BODY_DAY,
            record.as_object().unwrap().clone(),
        )
        .unwrap();
        std::fs::create_dir_all(root.path().join("chronicle/20261011/phone/060000_300")).unwrap();
        let capture = json!({"id":"cap","activity":"reading","title":"Early pages","segments":["060000_300"],"source":"user"});
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "body",
            "20261011",
            capture.as_object().unwrap().clone(),
        )
        .unwrap();

        let (_, view) = body_call(root.path(), "view", None, None).await;
        let night_item = view["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == "body_n1")
            .unwrap()
            .clone();
        assert_eq!(night_item["beside"][0]["title"], "Early pages", "{view}");

        let request = Request::builder()
            .uri("/app/activities/api/day/20261011/view")
            .body(Body::empty())
            .unwrap();
        let response = gated(root.path(), fixed_clock())
            .oneshot(request)
            .await
            .unwrap();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let next: Value = serde_json::from_slice(&bytes).unwrap();
        let cap = next["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == "cap")
            .unwrap()
            .clone();
        assert_eq!(cap["beside"][0]["kind"], "sleep", "{next}");
    }

    #[tokio::test]
    async fn a_bad_line_costs_only_itself_in_the_day_view() {
        let root = body_journal();
        let activities = root.path().join("facets/body/activities");
        // A half-written line and a line that isn't text on the day itself, and
        // one that isn't text on a day whose records group with it.
        let today = activities.join(format!("{BODY_DAY}.jsonl"));
        let mut bytes = std::fs::read(&today).unwrap();
        bytes.extend_from_slice(b"{\"id\":\"body_q\",\"sou\n\xff\xfe not text\n");
        std::fs::write(&today, &bytes).unwrap();
        std::fs::write(activities.join("20261008.jsonl"), b"\xff\xfe not a line\n").unwrap();
        let (status, view) = body_call(root.path(), "view", None, None).await;
        assert_eq!(status, StatusCode::OK, "{view}");
        let items = view["items"].as_array().unwrap();
        assert_eq!(items.len(), 1, "{view}");
        assert_eq!(items[0]["accounts"].as_array().unwrap().len(), 2, "{view}");
        // Hiding the group still works, and keeps the half-written line.
        let (status, _) = body_call(
            root.path(),
            "record/body_w/mute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let bytes = std::fs::read(&today).unwrap();
        // The write kept the line that isn't text, byte for byte.
        assert!(bytes.windows(2).any(|pair| pair == b"\xff\xfe"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("{\"id\":\"body_q\",\"sou"), "{text}");
        assert_eq!(text.matches("\"hidden\":true").count(), 2, "{text}");
    }

    #[tokio::test]
    async fn a_line_that_isnt_text_costs_only_itself_for_a_capture_owner() {
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let activities = root.path().join("facets/work/activities");
        std::fs::create_dir_all(&activities).unwrap();
        let capture = json!({"id":"cap","activity":"reading","title":"Early pages","segments":["060000_300"],"source":"user"});
        let mut bytes = format!("{capture}\n").into_bytes();
        bytes.extend_from_slice(b"\xff\xfe not text\n");
        std::fs::write(activities.join(format!("{BODY_DAY}.jsonl")), &bytes).unwrap();
        let (status, view) = body_call(root.path(), "view", None, None).await;
        assert_eq!(status, StatusCode::OK, "{view}");
        let items = view["items"].as_array().unwrap();
        assert_eq!(items.len(), 1, "{view}");
        assert_eq!(items[0]["id"], "cap", "{view}");
        // Its own read answers too, also once it's hidden. One that isn't there is
        // still not found, and a day that can't be read at all still says so.
        let day = activities.join(format!("{BODY_DAY}.jsonl"));
        let own = |id: &'static str| {
            let path = format!("record/{id}?facet=work");
            let root = root.path().to_owned();
            async move { body_call(&root, &path, None, None).await }
        };
        let (status, body) = own("cap").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["record"]["title"], "Early pages", "{body}");
        assert_eq!(own("nope").await.0, StatusCode::NOT_FOUND);
        let mut hidden = capture.clone();
        hidden["hidden"] = json!(true);
        let mut bytes = b"\xff\xfe not text\n".to_vec();
        bytes.extend_from_slice(format!("{hidden}\n").as_bytes());
        std::fs::write(&day, &bytes).unwrap();
        let (status, body) = own("cap").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["record"]["hidden"], true, "{body}");
        std::fs::remove_file(&day).unwrap();
        assert_eq!(own("cap").await.0, StatusCode::NOT_FOUND);
        std::fs::create_dir(&day).unwrap();
        assert_eq!(own("cap").await.0, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn an_unhide_that_cannot_read_the_group_says_so_and_a_retry_finishes() {
        let root = body_journal();
        let (status, _) = body_call(
            root.path(),
            "record/body_w/mute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        // A day the group is read across can't be read at all.
        let blocked = root.path().join("facets/body/activities/20261009.jsonl");
        std::fs::create_dir_all(&blocked).unwrap();
        let (status, _) = body_call(
            root.path(),
            "record/body_w/unmute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_ne!(status, StatusCode::OK);
        std::fs::remove_dir(&blocked).unwrap();
        let (status, _) = body_call(
            root.path(),
            "record/body_w/unmute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let rows =
            solstone_core_facets::read_activity_records_strict(root.path(), "body", BODY_DAY)
                .unwrap();
        assert!(rows.iter().all(|row| row["hidden"] == false), "{rows:?}");
    }

    // Waits out the journal lock's ten seconds, so it runs in the full gate.
    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn an_unhide_whose_other_member_cant_be_written_says_so_and_a_retry_finishes() {
        let root = body_journal();
        add_late_run_across_midnight(root.path());
        let (status, _) = body_call(
            root.path(),
            "record/body_lw/mute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        // The other member's day is busy: its write can't finish.
        let other = root.path().join("facets/body/activities/20261011.jsonl");
        let held = solstone_core_journal_io::hold_lock(
            &other,
            solstone_core_journal_io::LockOptions::default(),
        )
        .unwrap();
        let (status, _) = body_call(
            root.path(),
            "record/body_lw/unmute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_ne!(status, StatusCode::OK);
        drop(held);
        let (status, _) = body_call(
            root.path(),
            "record/body_lw/unmute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let rows =
            solstone_core_facets::read_activity_records_strict(root.path(), "body", "20261011")
                .unwrap();
        assert!(rows.iter().all(|row| row["hidden"] == false), "{rows:?}");
    }

    #[tokio::test]
    async fn the_calendar_counts_events_up_to_today_and_none_after() {
        const GOLDEN: &str = include_str!("../../../../fixtures/calendar_notes/golden.jsonl");
        let root = tempfile::Builder::new().tempdir_in("/var/tmp").unwrap();
        write(
            &root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1767225600},"identity":{"timezone":"America/Denver"}}"#,
        );
        write(
            &root.path().join("streams/phone_calendar.json"),
            &json!({
                "name": "phone_calendar", "kind": "observer", "host": null, "platform": null,
                "created_at": 0, "last_day": null, "last_segment": null, "seq": 1,
                "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "source": "calendar",
            })
            .to_string(),
        );
        let event = |id: &str, day: &str| {
            GOLDEN
                .lines()
                .next()
                .unwrap()
                .replace("6CF25C80-68D2-44D9-B52C-6CAD5BEC8C10", id)
                .replace("2026-10-19T", "2026-05-01T")
                .replace("2026-10-27T", &format!("{day}T"))
        };
        let lines = [
            event("11111111-1111-4111-8111-111111111111", "2026-05-14"),
            event("22222222-2222-4222-8222-222222222222", "2026-05-15"),
            event("33333333-3333-4333-8333-333333333333", "2026-05-16"),
            event("44444444-4444-4444-8444-444444444444", "2026-06-02"),
        ]
        .join("\n")
            + "\n";
        let dir = root
            .path()
            .join("chronicle/20260501/phone_calendar/094200_0");
        write(
            &dir.join("stream.json"),
            r#"{"stream":"phone_calendar","prev_day":null,"prev_segment":null,"seq":1}"#,
        );
        write(
            &dir.join(format!(
                "calendar_{:x}.jsonl",
                <sha2::Sha256 as sha2::Digest>::digest(lines.as_bytes())
            )),
            &lines,
        );
        solstone_core_indexer_store::scan::scan_journal(root.path(), true).unwrap();
        let get = |clock: Clock, uri: &'static str| async {
            request(gated(root.path(), clock), "GET", uri, None).await.1
        };
        let may = "/app/activities/api/stats/202605";
        assert_eq!(
            get(fixed_clock(), may).await,
            json!({"20260514": 1, "20260515": 1})
        );
        let months = get(fixed_clock(), "/app/activities/api/index").await;
        assert!(months["months"].get("202606").is_none(), "{months}");
        // The days after have happened by then.
        assert_eq!(
            get(later_clock(), may).await,
            json!({"20260514": 1, "20260515": 1, "20260516": 1})
        );
    }

    #[tokio::test]
    async fn the_month_counts_a_body_group_once_and_not_once_hidden() {
        let root = body_journal();
        let month = || async {
            request(
                gated(root.path(), fixed_clock()),
                "GET",
                "/app/activities/api/stats/202610",
                None,
            )
            .await
            .1
        };
        assert_eq!(month().await[BODY_DAY], 1);
        let (status, _) = body_call(
            root.path(),
            "record/body_w/mute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(month().await.get(BODY_DAY).is_none());
    }

    /// A late run past midnight from the watch, filed on BODY_DAY, and the same
    /// run from an app that started after midnight, filed the next day.
    fn add_late_run_across_midnight(root: &Path) {
        use solstone_core_format::content::body_records::{
            BodyRow, RowKind, encode_rows, recorder_id,
        };
        for (id, by, day, key, start, end) in [
            (
                "lw",
                "Synthetic Watch",
                BODY_DAY,
                "230000_3600",
                "2026-10-10 23:50:00 -0600",
                "2026-10-11 01:00:00 -0600",
            ),
            (
                "la",
                "Synthetic App",
                "20261011",
                "000000_3600",
                "2026-10-11 00:01:00 -0600",
                "2026-10-11 01:00:00 -0600",
            ),
        ] {
            let mut row = BodyRow::new(
                RowKind::Experience,
                id.to_owned(),
                "apple_health",
                "HKWorkoutActivityTypeRunning",
                "Running".to_owned(),
            );
            row.experience = Some("workout".to_owned());
            row.start = Some(start.to_owned());
            row.end = Some(end.to_owned());
            row.by = Some(by.to_owned());
            let dir = root.join(format!("chronicle/{day}/import.apple_health/{key}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("body.jsonl"),
                encode_rows(std::slice::from_ref(&row)),
            )
            .unwrap();
            let record = json!({
                "id": format!("body_{id}"), "source": "body", "activity": "workout",
                "account": {"key": format!("import.apple_health\u{1f}{id}"), "start": start,
                    "end": end, "type": "running",
                    "recorder": recorder_id("import.apple_health", Some(by))},
            });
            let _ = solstone_core_facets::append_activity_record(
                root,
                "body",
                day,
                record.as_object().unwrap().clone(),
            )
            .unwrap();
        }
    }

    #[tokio::test]
    async fn a_group_across_midnight_shows_once_and_hides_as_one() {
        let root = body_journal();
        add_late_run_across_midnight(root.path());
        let (_, view) = body_call(root.path(), "view", None, None).await;
        let late = view["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == "body_lw")
            .unwrap_or_else(|| panic!("{view}"))
            .clone();
        assert_eq!(late["accounts"].as_array().unwrap().len(), 2, "{view}");
        // Under the next day, where the app's account is filed, it isn't shown again.
        let next = gated(root.path(), fixed_clock())
            .oneshot(
                Request::builder()
                    .uri("/app/activities/api/day/20261011/view")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let next: Value =
            serde_json::from_slice(&to_bytes(next.into_body(), usize::MAX).await.unwrap()).unwrap();
        assert!(!next.to_string().contains("body_l"), "{next}");
        // Hiding it hides both accounts, on both days.
        let (status, _) = body_call(
            root.path(),
            "record/body_lw/mute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let rows =
            solstone_core_facets::read_activity_records_strict(root.path(), "body", "20261011")
                .unwrap();
        assert_eq!(rows[0]["hidden"], true, "{rows:?}");
    }

    #[test]
    fn a_span_of_days_counts_each_as_counting_every_day_does() {
        let root = body_journal();
        add_late_run_across_midnight(root.path());
        // A record a year before, so every day counted spans two years.
        let row = json!({"id": "coding_090000_300", "activity": "coding", "segments": ["090000_300"], "source": "user"});
        std::fs::write(
            root.path().join("facets/body/activities/20251010.jsonl"),
            format!("{row}\n"),
        )
        .unwrap();
        let every = view::compute_day_counts(root.path(), None);
        assert!(every.contains_key("20251010") && every.contains_key(BODY_DAY));
        // The late run's second account is filed on 20261011 but shows under
        // BODY_DAY: a span that starts there still sees the group whole.
        for (from, to) in [
            ("20250000", "20259999"),
            ("20260000", "20269999"),
            ("20261011", "20261011"),
            ("20261011", "20269999"),
            (BODY_DAY, BODY_DAY),
        ] {
            let expected: std::collections::BTreeMap<String, usize> = every
                .iter()
                .filter(|(day, _)| from <= day.as_str() && day.as_str() <= to)
                .map(|(day, count)| (day.clone(), *count))
                .collect();
            assert_eq!(
                view::compute_day_counts_between(root.path(), None, from, to),
                expected,
                "{from}..{to}"
            );
        }
        let years: std::collections::BTreeSet<String> =
            every.keys().map(|day| day[..4].to_owned()).collect();
        assert_eq!(view::day_count_years(root.path(), None, "20261231"), years);
        assert_eq!(
            view::day_count_years(root.path(), None, "20251231"),
            ["2025".to_owned()].into()
        );
    }

    #[tokio::test]
    async fn a_body_group_shows_once_hides_as_one_and_owes_nothing_when_edited() {
        let root = body_journal();
        let (status, view) = body_call(root.path(), "view", None, None).await;
        assert_eq!(status, StatusCode::OK);
        let items = view["items"].as_array().unwrap();
        assert_eq!(items.len(), 1, "{view}");
        assert_eq!(items[0]["id"], "body_w");
        assert_eq!(items[0]["source"], "body");
        assert_eq!(items[0]["accounts"].as_array().unwrap().len(), 2);
        assert_eq!(items[0]["accounts"][0]["label"], "Running");
        let facet = view["facets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|facet| facet["name"] == "body")
            .unwrap();
        assert_eq!(facet["count"], 1);

        // An owner edit takes, and asks nothing to think again.
        let (status, body) = body_call(
            root.path(),
            "record/body_w/update?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({"patch": {"title": "Hill repeats"}})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["asked"], false);
        assert!(
            solstone_core_system::owner_ask::read(root.path())
                .unwrap_or_default()
                .is_empty()
        );

        // Anyone else finds no such record.
        let (status, _) = body_call(
            root.path(),
            "record/body_w/update?facet=body",
            None,
            Some(json!({"patch": {"title": "Renamed"}})),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // Hiding the group hides every member; unhiding shows the group again.
        let (status, _) = body_call(
            root.path(),
            "record/body_w/mute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let rows =
            solstone_core_facets::read_activity_records_strict(root.path(), "body", BODY_DAY)
                .unwrap();
        assert!(rows.iter().all(|row| row["hidden"] == true), "{rows:?}");
        let (_, view) = body_call(root.path(), "view", None, None).await;
        assert!(view["items"].as_array().unwrap().is_empty());
        assert_eq!(view["hidden_count"], 1);
        let (status, _) = body_call(
            root.path(),
            "record/body_w/unmute?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (_, view) = body_call(root.path(), "view", None, None).await;
        assert_eq!(view["items"].as_array().unwrap().len(), 1);
        assert_eq!(view["items"][0]["title"], "Hill repeats");
    }

    #[tokio::test]
    async fn the_owner_separates_a_body_group_for_good_and_no_one_else_can() {
        let root = body_journal();
        // Anyone but the owner is refused, and nothing is written.
        let before =
            solstone_core_facets::read_activity_records_strict(root.path(), "body", BODY_DAY)
                .unwrap();
        let (status, body) = body_call(
            root.path(),
            "record/body_x/separate?facet=body",
            None,
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "activity_owner_only");
        assert_eq!(
            solstone_core_facets::read_activity_records_strict(root.path(), "body", BODY_DAY)
                .unwrap(),
            before
        );

        // The owner takes one account out: two items now, each on its own.
        let (status, body) = body_call(
            root.path(),
            "record/body_x/separate?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["separated"], true);
        let (_, view) = body_call(root.path(), "view", None, None).await;
        let items = view["items"].as_array().unwrap();
        assert_eq!(items.len(), 2, "{view}");
        assert!(
            items
                .iter()
                .all(|item| item["accounts"].as_array().unwrap().len() == 1)
        );

        // Alone now, it has nothing to be separated from.
        let (status, body) = body_call(
            root.path(),
            "record/body_x/separate?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "activity_not_grouped");

        // A capture record or an unknown id isn't a body group member.
        let (status, _) = body_call(
            root.path(),
            "record/nope/separate?facet=body",
            Some(ACTOR_OWNER),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn playback_is_an_owner_field_and_only_a_boolean() {
        let root = corrected_journal();
        let before = day_bytes(root.path());
        for value in [json!("false"), json!(1), Value::Null] {
            let (status, body) = owner_patch(root.path(), json!({ "playback": value })).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{value}");
            assert_eq!(body["reason_code"], "activity_invalid", "{value}");
        }
        assert_eq!(day_bytes(root.path()), before);
        for value in [true, false] {
            let (status, body) = owner_patch(root.path(), json!({ "playback": value })).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["record"]["playback"], value);
            let record = body["record"].as_object().unwrap();
            assert!(solstone_core_facets::activity_field_held(
                record, "playback"
            ));
        }
    }

    #[tokio::test]
    async fn every_owner_correction_asks_the_journal_to_think_again() {
        let root = corrected_journal();
        let rec = solstone_core_system::owner_ask::AskedActivity {
            facet: "work".into(),
            activity: "rec".into(),
        };
        let mut expected = Vec::new();
        for patch in [
            json!({"details":"we met at the cafe"}),
            json!({"playback":true}),
            json!({"description":"a call"}),
            json!({"description":"a call"}),
            json!({"title":"Lunch"}),
        ] {
            let (status, body) = owner_patch(root.path(), patch.clone()).await;
            assert_eq!(status, StatusCode::OK, "{patch}");
            assert_eq!(body["asked"], true, "{patch}");
            expected.push(patch.get("title").is_none());
        }
        let (status, body) = as_actor(
            root.path(),
            "update",
            None,
            json!({"patch":{"details":"from the command line"}}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["asked"], false);
        let (status, body) = as_actor(
            root.path(),
            "edits/remove",
            Some(ACTOR_OWNER),
            json!({"position":1,"timestamp":"2026-05-15T12:00:00Z","actor":"owner:update"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["asked"], true);
        expected.push(true);
        let recorded = asks(root.path());
        assert_eq!(recorded.len(), expected.len());
        for ask in &recorded {
            assert_eq!(ask.day, CORRECTED_DAY);
            assert!(ask.thaw);
        }
        let named = recorded
            .iter()
            .map(|ask| ask.to_seed == std::collections::BTreeSet::from([rec.clone()]))
            .collect::<Vec<_>>();
        // Asks share one clock millisecond at most, so compare as a multiset.
        assert_eq!(
            named.iter().filter(|named| **named).count(),
            expected.iter().filter(|named| **named).count()
        );
        assert!(
            recorded
                .iter()
                .any(|ask| ask.to_seed.is_empty() && ask.thaw)
        );
    }

    /// Whether the day's pictures are to be matched again. Clears the mark.
    fn took_pictures_mark(root: &Path, day: &str) -> bool {
        std::fs::remove_file(root.join(format!("health/activity-media-pending/{day}.json"))).is_ok()
    }

    #[tokio::test]
    async fn a_days_pictures_are_matched_again_after_its_activities_change() {
        let root = corrected_journal();
        let root = root.path();
        let marked = || took_pictures_mark(root, CORRECTED_DAY);
        for actor in [None, Some(ACTOR_OWNER)] {
            for field in ["title", "description", "details"] {
                let patch = json!({"patch": {field: format!("{field} by {actor:?}")}});
                let (status, body) = as_actor(root, "update", actor, patch).await;
                assert_eq!(status, StatusCode::OK, "{body}");
                assert!(marked(), "{field} by {actor:?}");
            }
        }
        let (status, _) = owner_patch(root, json!({"playback": true})).await;
        assert_eq!(status, StatusCode::OK);
        assert!(!marked(), "a recording mark is not matched on");
        let (status, _) = owner_patch(root, json!({"title": "Lunch", "facet": "home"})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(!marked(), "nothing changed");

        for actor in [None, Some(ACTOR_OWNER)] {
            let (status, _) = as_actor(root, "mute", actor, json!({})).await;
            assert_eq!(status, StatusCode::OK);
            assert!(!marked(), "a hidden activity keeps its pictures");
            let (status, _) = as_actor(root, "unmute", actor, json!({})).await;
            assert_eq!(status, StatusCode::OK);
            assert!(marked(), "shown again by {actor:?}");
        }

        let records = format!("/app/activities/api/day/{CORRECTED_DAY}/records?facet=work");
        for (expected, matched) in [(StatusCode::OK, true), (StatusCode::CONFLICT, false)] {
            let body = Some(create_body(Some("111000_300")));
            let (status, _) = request(gated(root, fixed_clock()), "POST", &records, body).await;
            assert_eq!(status, expected);
            assert_eq!(marked(), matched);
        }
    }

    #[tokio::test]
    async fn no_picture_is_matched_to_a_body_record() {
        let root = body_journal();
        let title = json!({"patch": {"title": "Hill repeats"}});
        for (path, body) in [
            ("update", title),
            ("mute", json!({})),
            ("unmute", json!({})),
        ] {
            let path = format!("record/body_w/{path}?facet=body");
            let (status, _) = body_call(root.path(), &path, Some(ACTOR_OWNER), Some(body)).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(!took_pictures_mark(root.path(), BODY_DAY), "{path}");
        }
    }

    #[tokio::test]
    async fn a_change_is_kept_when_its_pictures_cant_be_asked_for() {
        let root = corrected_journal();
        let marks = root.path().join("health/activity-media-pending");
        write(&marks, "not a folder");
        for actor in [None, Some(ACTOR_OWNER)] {
            let title = json!({"patch": {"title": format!("Lunch by {actor:?}")}});
            for (path, body) in [
                ("update", title),
                ("mute", json!({})),
                ("unmute", json!({})),
            ] {
                let (status, body) = as_actor(root.path(), path, actor, body).await;
                assert_eq!(status, StatusCode::OK, "{path}: {body}");
            }
        }
        let records = format!("/app/activities/api/day/{CORRECTED_DAY}/records?facet=work");
        let body = Some(create_body(None));
        let (status, _) = request(gated(root.path(), fixed_clock()), "POST", &records, body).await;
        assert_eq!(status, StatusCode::OK);
        assert!(marks.is_file());
    }

    #[tokio::test]
    async fn pictures_the_owner_chose_stay_as_they_are_when_an_activity_is_shown_again() {
        use sha2::{Digest, Sha256};
        use solstone_core_facets::{ActivityMediaLink, VisualStillKey};
        use solstone_core_format::content::{LIBRARY_PHOTO_RESULT, PHOTO_OBSERVATION_FILENAME};

        let root = corrected_journal();
        let root = root.path();
        let photo = root.join(format!("chronicle/{CORRECTED_DAY}/photos/091000_1"));
        let bytes = b"\xff\xd8\xff\xe0img";
        std::fs::create_dir_all(&photo).unwrap();
        std::fs::write(photo.join("original.jpg"), bytes).unwrap();
        write(&photo.join(LIBRARY_PHOTO_RESULT), r#"{"status":"kept"}"#);
        let sha = format!("{:x}", Sha256::digest(bytes));
        let observation = json!({
            "schema": 1, "observation_revision": 1,
            "source": {"day": CORRECTED_DAY, "stream": "photos", "segment": "091000_1",
                "artifact_selector": "original.jpg", "source_sha256": sha},
            "width": 10, "height": 10, "format": "jpeg",
            "time": {"captured_at": "2026-05-10T09:10:00Z", "placed_at": "2026-05-10T09:10:00",
                "utc_offset_seconds": 0, "precision": "second",
                "provenance": "library_metadata", "time_source": "capture"},
            "state": "ready", "retry_count": 0,
            "description": {"text": "a lantern", "attribution": "model"},
            "faces": [], "faces_checked": true, "updated_at": "2026-05-10T09:10:05Z"
        });
        write(
            &photo.join(PHOTO_OBSERVATION_FILENAME),
            &observation.to_string(),
        );
        let matched = json!({
            "ref": {"day": CORRECTED_DAY, "stream": "photos", "segment": "091000_1", "kind": "photo",
                "artifact_selector": "original.jpg", "source_sha256": sha, "observation_revision": 1},
            "relation": "artifact_shown", "origin": "auto_talent",
            "evidence": ["still.description", "activity.title"], "rank": 1,
            "policy_version": "activity-media-v1", "packet_fingerprint": "fp",
            "linked_at": "2026-05-10T15:00:00Z"
        });
        let home = solstone_core_facets::admit_activity_destination(root, "work").unwrap();
        let row = |id: &str, media: Value| json!({"id": id, "destination_id": home, "title": id, "segments": ["090000_1200"], "media": media});
        write(
            &root.join(format!("facets/work/activities/{CORRECTED_DAY}.jsonl")),
            &format!(
                "{}\n{}\n{}\n",
                row("without", json!([matched])),
                row("before", json!([matched])),
                row("with", json!([])),
            ),
        );
        let key = json!({"day": CORRECTED_DAY, "stream": "photos", "segment": "091000_1", "artifact_selector": "original.jpg"});
        owner_post(root, "work", "without", "media/remove", json!({"key": key})).await;
        let target = json!({"facet": "work", "day": CORRECTED_DAY, "id": "with"});
        let moved = json!({"key": key, "target": target});
        owner_post(root, "work", "before", "media/move", moved).await;
        for id in ["without", "with"] {
            owner_post(root, "work", id, "mute", json!({})).await;
            owner_post(root, "work", id, "unmute", json!({})).await;
        }
        assert!(took_pictures_mark(root, CORRECTED_DAY));

        // The matcher now gives the picture to the one it was taken out of.
        let key: VisualStillKey = serde_json::from_value(key).unwrap();
        let link: ActivityMediaLink = serde_json::from_value(matched).unwrap();
        solstone_core_facets::apply_activity_media_cluster_checked(
            root,
            CORRECTED_DAY,
            &["work".to_owned()].into(),
            &[key].into(),
            &std::collections::BTreeSet::new(),
            true,
            &[(("work".to_owned(), "without".to_owned()), vec![link])].into(),
        )
        .unwrap();
        for (id, pictures) in [("without", 0), ("with", 1)] {
            let uri = format!("/app/activities/api/day/{CORRECTED_DAY}/record/{id}?facet=work");
            let (_, body) = request(gated(root, fixed_clock()), "GET", &uri, None).await;
            let shown = body["media"].as_array().map_or(0, Vec::len);
            assert_eq!(shown, pictures, "{id}: {body}");
        }
    }

    /// One stream's stretch held by an activity in "work" and, overlapping
    /// it by one segment, in "home"; beside them an activity of "home" over
    /// other segments and one of "other" over the same key on another stream.
    fn stretch_journal() -> tempfile::TempDir {
        let root = phase_root("established_empty");
        for (facet, title) in [("work", "Work"), ("home", "Home"), ("other", "Other")] {
            solstone_core_facets::create_facet(root.path(), facet, title, "", "", "", None)
                .unwrap();
        }
        for (facet, record) in [
            (
                "work",
                json!({"id":"rec","activity":"meeting","title":"Seed","segments":["090000_300","090500_300"],"stream":"default","edits":[]}),
            ),
            (
                "home",
                json!({"id":"copy","activity":"video","title":"Watching","segments":["090500_300","091000_300"],"stream":"default","edits":[]}),
            ),
            (
                "home",
                json!({"id":"apart","activity":"chores","title":"Apart","segments":["100000_300"],"stream":"default","edits":[]}),
            ),
            (
                "other",
                json!({"id":"elsewhere","activity":"call","title":"Phone","segments":["090000_300"],"stream":"phone","edits":[]}),
            ),
        ] {
            let _ = solstone_core_facets::append_activity_record(
                root.path(),
                facet,
                CORRECTED_DAY,
                record.as_object().unwrap().clone(),
            )
            .unwrap();
        }
        root
    }

    async fn owner_post(root: &Path, facet: &str, id: &str, path: &str, body: Value) -> Value {
        let response = gated(root, fixed_clock())
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!(
                        "/app/activities/api/day/{CORRECTED_DAY}/record/{id}/{path}?facet={facet}"
                    ))
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(ACTOR_HEADER, ACTOR_OWNER)
                    .body(Body::from(serde_json::to_vec(&body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn stored(root: &Path, facet: &str, id: &str) -> ActivityRecord {
        solstone_core_facets::get_activity_record(root, facet, CORRECTED_DAY, id)
            .unwrap()
            .unwrap()
    }

    #[tokio::test]
    async fn a_correction_holds_for_every_copy_of_its_stretch_and_comes_off_them_all() {
        use solstone_core_facets::stretch::correction_segments;
        let root = stretch_journal();
        let asked = |facet: &str, activity: &str| solstone_core_system::owner_ask::AskedActivity {
            facet: facet.into(),
            activity: activity.into(),
        };
        let body = owner_post(
            root.path(),
            "work",
            "rec",
            "update",
            json!({"patch":{"details":"Juliet ran the demo, not me.","title":"Run-through"}}),
        )
        .await;
        assert_eq!(body["asked"], true);
        let body = owner_post(
            root.path(),
            "work",
            "rec",
            "update",
            json!({"patch":{"playback":true}}),
        )
        .await;
        assert_eq!(body["asked"], true);
        let (rec, copy) = (
            stored(root.path(), "work", "rec"),
            stored(root.path(), "home", "copy"),
        );
        assert_eq!(copy["details"], "Juliet ran the demo, not me.");
        assert_eq!(copy["playback"], true);
        // The title is the corrected activity's own.
        assert_eq!(rec["title"], "Run-through");
        assert_eq!(copy["title"], "Watching");
        // The copy knows the part of its time the correction speaks for.
        assert_eq!(
            correction_segments(&copy, "details"),
            Some(vec!["090500_300".to_owned()])
        );
        assert_eq!(correction_segments(&rec, "details"), None);
        for (facet, id) in [("home", "apart"), ("other", "elsewhere")] {
            let other = stored(root.path(), facet, id);
            assert_eq!(other["details"], "", "{id}");
            assert!(other.get("playback").is_none(), "{id}");
        }
        let both = std::collections::BTreeSet::from([asked("home", "copy"), asked("work", "rec")]);
        assert!(asks(root.path()).iter().all(|ask| ask.to_seed == both));

        // Taken back from the copy, the account comes off the corrected
        // activity too; the recording mark stays on both.
        let position = copy["edits"]
            .as_array()
            .unwrap()
            .iter()
            .position(|edit| edit["set"].get("details").is_some())
            .unwrap();
        let body = owner_post(
            root.path(),
            "home",
            "copy",
            "edits/remove",
            json!({"position":position,"timestamp":"2026-05-15T12:00:00Z","actor":"owner:update"}),
        )
        .await;
        assert_eq!(body["asked"], true);
        let (rec, copy) = (
            stored(root.path(), "work", "rec"),
            stored(root.path(), "home", "copy"),
        );
        assert_eq!(rec["details"], "");
        assert_eq!(copy["details"], "");
        assert_eq!(rec["playback"], true);
        assert_eq!(copy["playback"], true);
        assert!(asks(root.path()).last().unwrap().to_seed == both);
    }

    #[tokio::test]
    async fn a_correction_stands_when_its_ask_cannot_be_saved() {
        let root = corrected_journal();
        write(&root.path().join("health/owner-asks.json"), "{");
        let (status, body) =
            owner_patch(root.path(), json!({"details":"it was a rehearsal"})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["asked"], false);
        assert_eq!(body["ask_reason"], "owner_asks_unreadable");
        assert_eq!(body["record"]["details"], "it was a rehearsal");
        let stored =
            solstone_core_facets::get_activity_record(root.path(), "work", CORRECTED_DAY, "rec")
                .unwrap()
                .unwrap();
        assert_eq!(stored["details"], "it was a rehearsal");
        assert_eq!(stored["edits"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn an_action_log_failure_still_asks() {
        let root = corrected_journal();
        write(&root.path().join("facets/work/logs"), "not a directory");
        let (status, _) = owner_patch(root.path(), json!({"details":"it was a rehearsal"})).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(asks(root.path()).len(), 1);
    }

    #[tokio::test]
    async fn only_the_owner_removes_an_edit_and_a_refusal_changes_nothing() {
        let root = corrected_journal();
        owner_patch(root.path(), json!({"description":"a call"})).await;
        as_actor(root.path(), "mute", Some(ACTOR_OWNER), json!({})).await;
        let before = day_bytes(root.path());
        let asked = asks(root.path()).len();
        let at = "2026-05-15T12:00:00Z";
        for (actor, edit, status, reason) in [
            (
                None,
                json!({"position":0,"timestamp":at,"actor":"owner:update"}),
                StatusCode::FORBIDDEN,
                "activity_owner_only",
            ),
            (
                Some("owner:update"),
                json!({"position":0,"timestamp":at,"actor":"owner:update"}),
                StatusCode::FORBIDDEN,
                "activity_owner_only",
            ),
            (
                Some(ACTOR_OWNER),
                json!({"position":0,"timestamp":"2026-05-15T12:00:01Z","actor":"owner:update"}),
                StatusCode::CONFLICT,
                "activity_edit_mismatch",
            ),
            (
                Some(ACTOR_OWNER),
                json!({"position":0,"timestamp":at,"actor":"cli:update"}),
                StatusCode::CONFLICT,
                "activity_edit_mismatch",
            ),
            (
                Some(ACTOR_OWNER),
                json!({"position":1,"timestamp":at,"actor":"owner:mute"}),
                StatusCode::CONFLICT,
                "activity_edit_not_removable",
            ),
            (
                Some(ACTOR_OWNER),
                json!({"position":2,"timestamp":at,"actor":"owner:update"}),
                StatusCode::NOT_FOUND,
                "activity_edit_not_found",
            ),
            (
                Some(ACTOR_OWNER),
                json!({"position":"0","timestamp":at,"actor":"owner:update"}),
                StatusCode::BAD_REQUEST,
                "activity_invalid",
            ),
        ] {
            let (got, body) = as_actor(root.path(), "edits/remove", actor, edit.clone()).await;
            assert_eq!(got, status, "{edit}");
            assert_eq!(body["reason_code"], reason, "{edit}");
        }
        assert_eq!(day_bytes(root.path()), before);
        assert_eq!(asks(root.path()).len(), asked);
        let (status, body) = as_actor(
            root.path(),
            "edits/remove",
            Some(ACTOR_OWNER),
            json!({"position":0,"timestamp":at,"actor":"owner:update"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["record"]["description"], "seen");
        let (status, body) = as_actor(
            root.path(),
            "edits/remove",
            Some(ACTOR_OWNER),
            json!({"position":0,"timestamp":at,"actor":"owner:update"}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "activity_edit_already_removed");
    }

    #[tokio::test]
    async fn the_day_view_says_what_each_correction_is_doing() {
        use solstone_core_system::{activity_provenance, owner_ask};
        let root = phase_root("established_empty");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let recorded = |actor: &str, set: Value| json!({"timestamp":"t","actor":actor,"fields":set.as_object().unwrap().keys().collect::<Vec<_>>(),"note":"","set":set,"before":{}});
        let rows = [
            json!({"id":"plain","activity":"meeting","title":"Plain","details":""}),
            json!({"id":"told","activity":"meeting","title":"Told","details":"my account"}),
            json!({"id":"recording","activity":"meeting","title":"Rec","playback":true}),
            json!({"id":"renamed","activity":"meeting","title":"Renamed","description":"mine","edits":[recorded("owner:update", json!({"description":"mine"}))]}),
            json!({"id":"retracted","activity":"meeting","title":"Retracted","description":"journal","edits":[
                {"timestamp":"t0","actor":"cli:create","fields":["title"],"note":"created"},
                {"timestamp":"t1","actor":"owner:update","fields":["title"],"note":""},
                recorded("owner:update", json!({"description":"gone"})),
                {"timestamp":"t3","actor":"owner:mute","fields":["hidden"],"note":"muted"},
                {"timestamp":"t4","actor":"owner:unmute","fields":["hidden"],"note":"unmuted"},
                recorded("cli:update", json!({"title":"Retracted"})),
            ]}),
            json!({"id":"updating","activity":"meeting","title":"Updating","details":"again"}),
            json!({"id":"finished","activity":"meeting","title":"Finished","details":"again"}),
        ];
        let mut rows = rows.map(|row| row.to_string()).join("\n");
        rows.push('\n');
        write(
            &root
                .path()
                .join(format!("facets/work/activities/{CORRECTED_DAY}.jsonl")),
            &rows,
        );
        // The retracted correction is removed.
        let path = root
            .path()
            .join(format!("facets/work/activities/{CORRECTED_DAY}.jsonl"));
        let text = std::fs::read_to_string(&path).unwrap().replace(
            r#""set":{"description":"gone"}"#,
            r#""removed":"t9","set":{"description":"gone"}"#,
        );
        std::fs::write(&path, text).unwrap();
        let asked = |id: &str| owner_ask::AskedActivity {
            facet: "work".into(),
            activity: id.into(),
        };
        owner_ask::record(
            root.path(),
            CORRECTED_DAY,
            &[asked("updating")],
            true,
            20_000,
        )
        .unwrap();
        let waiting = owner_ask::record(
            root.path(),
            CORRECTED_DAY,
            &[asked("finished")],
            true,
            20_000,
        )
        .unwrap();
        owner_ask::update(root.path(), &waiting.id, |current| {
            let mut next = current.clone();
            next.to_seed.clear();
            next.seeded.insert(asked("finished"));
            Some(Some(next))
        })
        .unwrap();
        for (id, finished_at) in [("updating", 10), ("finished", 30)] {
            let provenance =
                activity_provenance::input_path(root.path(), CORRECTED_DAY, "work", id);
            write(&provenance, "{}");
            std::fs::File::options()
                .write(true)
                .open(&provenance)
                .unwrap()
                .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(finished_at))
                .unwrap();
        }
        let view = |root: &Path| {
            let root = root.to_path_buf();
            async move {
                let (status, body) = request(
                    gated(&root, fixed_clock()),
                    "GET",
                    &format!("/app/activities/api/day/{CORRECTED_DAY}/view"),
                    None,
                )
                .await;
                assert_eq!(status, StatusCode::OK);
                body["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|item| (item["id"].as_str().unwrap().to_owned(), item.clone()))
                    .collect::<std::collections::BTreeMap<_, _>>()
            }
        };
        let items = view(root.path()).await;
        for (id, corrected, updating) in [
            ("plain", false, false),
            ("told", true, false),
            ("recording", true, false),
            ("renamed", true, false),
            ("retracted", false, false),
            ("updating", true, true),
            ("finished", true, false),
        ] {
            assert_eq!(items[id]["corrected"], corrected, "{id}");
            assert_eq!(items[id]["updating"], updating, "{id}");
        }
        assert_eq!(items["retracted"]["edited_by_owner"], true);
        assert_eq!(items["renamed"]["edited_by_owner"], true);
        let history = items["retracted"]["edits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|edit| {
                (
                    edit["position"].as_u64().unwrap(),
                    edit["removable"].as_bool().unwrap(),
                    edit["removed"].as_bool().unwrap(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            history,
            [
                (0, false, false),
                (1, false, false),
                (2, false, true),
                (3, false, false),
                (4, false, false),
                (5, true, false),
            ]
        );
        assert_eq!(items["renamed"]["edits"][0]["removable"], true);

        write(&root.path().join("health/owner-asks.json"), "{");
        let items = view(root.path()).await;
        assert!(items.values().all(|item| item["updating"] == false));
        assert_eq!(items["told"]["corrected"], true);
    }

    #[tokio::test]
    async fn activity_media_routes_enforce_owner_hidden_and_strip_raw_fields_on_list() {
        use sha2::{Digest, Sha256};

        let root = tempfile::tempdir().unwrap();
        let day = "20261115";
        write(
            &root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1767225600},"identity":{"timezone":"UTC"},"facets":{"work":{"title":"Work"},"personal":{"title":"Personal"}}}"#,
        );
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root.path(), "personal", "Personal", "", "", "", None)
            .unwrap();
        let w_id = solstone_core_facets::admit_activity_destination(root.path(), "work").unwrap();
        let p_id =
            solstone_core_facets::admit_activity_destination(root.path(), "personal").unwrap();

        let seg_dir = root.path().join(format!("chronicle/{day}/photos/141000_1"));
        std::fs::create_dir_all(&seg_dir).unwrap();
        let bytes = b"\xff\xd8\xff\xe0img";
        std::fs::write(seg_dir.join("original.jpg"), bytes).unwrap();
        std::fs::write(
            seg_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"kept"}"#,
        )
        .unwrap();
        let sha = format!("{:x}", Sha256::digest(bytes));
        let obs = json!({
            "schema": 1,
            "observation_revision": 1,
            "source": {
                "day": day,
                "stream": "photos",
                "segment": "141000_1",
                "artifact_selector": "original.jpg",
                "source_sha256": sha
            },
            "width": 10,
            "height": 10,
            "format": "jpeg",
            "time": {
                "captured_at": "2026-11-15T14:10:00Z",
                "placed_at": "2026-11-15T14:10:00",
                "utc_offset_seconds": 0,
                "precision": "second",
                "provenance": "library_metadata",
                "time_source": "capture"
            },
            "state": "ready",
            "retry_count": 0,
            "description": { "text": "whiteboard\\!", "attribution": "model" },
            "faces": [],
            "faces_checked": true,
            "updated_at": "2026-11-15T14:10:05Z"
        });
        std::fs::write(
            seg_dir.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
            obs.to_string(),
        )
        .unwrap();

        let link = json!({
            "ref": {
                "day": day, "stream": "photos", "segment": "141000_1",
                "kind": "photo", "artifact_selector": "original.jpg",
                "source_sha256": sha, "observation_revision": 1
            },
            "relation": "artifact_shown",
            "origin": "auto_talent",
            "evidence": ["still.description", "activity.title"],
            "rank": 1,
            "policy_version": "activity-media-v1",
            "packet_fingerprint": "fp",
            "linked_at": "2026-11-15T15:00:00Z"
        });
        write(
            &root
                .path()
                .join(format!("facets/work/activities/{day}.jsonl")),
            &format!(
                "{}\n{}\n{}\n",
                json!({"id":"photo","destination_id":w_id,"title":"a whiteboard","stream":"photos","segments":["141000_1"]}),
                json!({"id":"shared","destination_id":w_id,"title":"work sync","segments":["140000_600"],"media":[link]}),
                json!({"id":"hid","destination_id":w_id,"title":"hidden act","hidden":true,"segments":["140000_600"],"media":[link]}),
            ),
        );
        write(
            &root
                .path()
                .join(format!("facets/personal/activities/{day}.jsonl")),
            &format!(
                "{}\n",
                json!({"id":"shared","destination_id":p_id,"title":"personal walk","segments":["140000_600"]}),
            ),
        );

        // Sibling list route must strip raw media & media_corrections.
        let (st, list_body) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            &format!("/app/activities/api/day/{day}/records?facet=work"),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let rec0 = &list_body["items"][0]["record"];
        assert!(
            rec0.get("media").is_none(),
            "list route must not expose raw media"
        );
        assert!(rec0.get("media_corrections").is_none());

        // Single record route returns hydrated media with plain_text_from_literal alt.
        let (st, rec_body) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            &format!("/app/activities/api/day/{day}/record/shared?facet=work"),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(rec_body["media"].as_array().unwrap().len(), 1);
        assert_eq!(rec_body["media"][0]["alt"], "whiteboard!");
        assert!(rec_body.get("own_media").is_none());

        // One made from a single picture says which, until the picture is private.
        let own_picture = || async {
            let uri = format!("/app/activities/api/day/{day}/record/photo?facet=work");
            let (st, body) = request(gated(root.path(), fixed_clock()), "GET", &uri, None).await;
            assert_eq!(st, StatusCode::OK);
            assert!(body.get("media").is_none());
            body["own_media"].clone()
        };
        let own = own_picture().await;
        assert_eq!(own["alt"], "whiteboard!");
        assert_eq!(
            own["serve_url"],
            format!("/app/transcripts/api/serve_file/{day}/photos/141000_1/original.jpg")
        );
        let kept = seg_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT);
        std::fs::write(&kept, br#"{"status":"private"}"#).unwrap();
        assert_eq!(own_picture().await, Value::Null);
        std::fs::write(&kept, br#"{"status":"kept"}"#).unwrap();

        // Missing owner actor -> 403.
        let key_body = json!({"key":{"day":day,"stream":"photos","segment":"141000_1","artifact_selector":"original.jpg"}});
        let (st, _) = request(
            gated(root.path(), fixed_clock()),
            "POST",
            &format!("/app/activities/api/day/{day}/record/shared/media/remove?facet=work"),
            Some(key_body.clone()),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);

        let post_owner = |uri: String, payload: Value| {
            let app = gated(root.path(), fixed_clock());
            async move {
                use axum::body::Body;
                use tower::ServiceExt as _;
                let req = axum::http::Request::builder()
                    .method("POST")
                    .uri(uri)
                    .header(ACTOR_HEADER, ACTOR_OWNER)
                    .header("content-type", "application/json")
                    .body(Body::from(payload.to_string()))
                    .unwrap();
                let resp = app.oneshot(req).await.unwrap();
                let status = resp.status();
                let raw = axum::body::to_bytes(resp.into_body(), usize::MAX)
                    .await
                    .unwrap();
                let val: Value = serde_json::from_slice(&raw).unwrap_or(Value::Null);
                (status, val)
            }
        };

        // Hidden activity -> 409.
        let (st, _) = post_owner(
            format!("/app/activities/api/day/{day}/record/hid/media/remove?facet=work"),
            key_body.clone(),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT);

        // Missing record -> 404.
        let (st, _) = post_owner(
            format!("/app/activities/api/day/{day}/record/nope/media/remove?facet=work"),
            key_body.clone(),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);

        // Remove -> restore -> move across facets sharing the same span_id (`shared`).
        let (st, rem) = post_owner(
            format!("/app/activities/api/day/{day}/record/shared/media/remove?facet=work"),
            key_body.clone(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(rem["media"].as_array().unwrap().is_empty());
        assert_eq!(rem["removed_media"].as_array().unwrap().len(), 1);

        let (st, rest) = post_owner(
            format!("/app/activities/api/day/{day}/record/shared/media/restore?facet=work"),
            key_body.clone(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(rest["media"].as_array().unwrap().len(), 1);
        assert_eq!(rest["media"][0]["origin"], "owner");

        let move_body = json!({
            "key": key_body["key"],
            "target": {"facet":"personal","day":day,"id":"shared"}
        });
        let (st, mv) = post_owner(
            format!("/app/activities/api/day/{day}/record/shared/media/move?facet=work"),
            move_body,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(mv["media"].as_array().unwrap().is_empty());
        assert_eq!(mv["target_title"], "personal walk");

        // Destination personal/shared now shows pinned link.
        let (st, dst_body) = request(
            gated(root.path(), fixed_clock()),
            "GET",
            &format!("/app/activities/api/day/{day}/record/shared?facet=personal"),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(dst_body["media"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn resolve_participation_owner_day_detection_does_not_poison_polite_guards() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "tian_zhong",
            &json!({"id":"tian_zhong","name":"田中","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        std::fs::create_dir_all(root.join("facets/work/entities")).unwrap();
        // Raw day detection uses slug id `"tian_zhong_san"` != saved `"tian_zhong"`.
        std::fs::write(
            root.join("facets/work/entities/20261226.jsonl"),
            format!(
                "{}\n",
                json!({"id":"tian_zhong_san","name":"田中さん","type":"Person"})
            ),
        )
        .unwrap();

        let raw = json!([{"name": "田中", "role": "participant"}]);
        let resolved =
            resolve_participation(root, "work", "20261226", "rec_1", Some(&raw)).unwrap();
        assert_eq!(
            resolved[0]["entity_id"],
            json!("tian_zhong_san"),
            "day detection of owner's polite mention must not poison other_person_guard_bases"
        );
    }
}
