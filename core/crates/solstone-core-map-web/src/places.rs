// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places, one place, a place's edit menu, and a week of stays.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path as RoutePath, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use jiff::Span;
use jiff::civil::Date;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_convey_http::window_catalog::{response_locale, text};
use solstone_core_location::lately::Lately;
use solstone_core_location::places::{Alias, PlaceStore, clean_name};
use solstone_core_location::stops::{Line, stop_lines, with_photos_folded};
use solstone_core_location::{OwnerTime, PlaceReadError, PlaceView};
use solstone_core_time::day_key;

use crate::{
    AppState, area_json, invalid_day, invalid_month, line_json, place_json, round, town_json,
    valid_day, valid_month,
};

pub(crate) fn valid_id(id: &str) -> bool {
    id.len() == 12
        && id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

pub(crate) fn unknown_place(locale: &str) -> Response {
    error_envelope(
        "unknown_place",
        text(locale, "journal.window.map.response.place.unknown"),
        text(locale, "journal.window.map.response.place.unknown.detail"),
        StatusCode::NOT_FOUND,
    )
    .into_response()
}

pub(super) fn names_unavailable(locale: &str, detail: String) -> Response {
    error_envelope(
        "area_names_unavailable",
        text(locale, "journal.window.map.response.area.unavailable"),
        detail,
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .into_response()
}

// A decoder error can quote a field from the owner's file.
fn store_detail(error: &std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::InvalidData {
        "places.json: invalid data or unsupported version".to_owned()
    } else {
        format!("places.json: {}", error.kind())
    }
}

pub(super) fn places_unavailable(locale: &str, error: &std::io::Error) -> Response {
    error_envelope(
        "places_unavailable",
        text(locale, "journal.window.map.response.places.unavailable"),
        store_detail(error),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}

fn read_error(locale: &str, error: PlaceReadError) -> Response {
    match error {
        PlaceReadError::Store(error) => places_unavailable(locale, &error),
        PlaceReadError::Area(error) => names_unavailable(locale, error.to_string()),
    }
}

fn view_json(view: &PlaceView, with_stays: bool, locale: &str) -> Value {
    let place = &view.place;
    let mut value = json!({
        "id": place.id,
        "label": view.label_in(locale),
        "owner_name": place.owner_name_in(locale),
        "name": place.name,
        "alias": place.alias.map(Alias::as_str),
        "hidden": place.hidden,
        "lat": round(place.latitude),
        "lon": round(place.longitude),
        "area": area_json(&view.area, locale),
        "words": view.words.as_ref().map(place_json),
        "dates": view.description.days.len(),
        "first": view.description.days.first(),
        "last": view.description.days.last(),
        "night_dates": view.description.night_dates,
    });
    if with_stays {
        let time = |time: &Option<OwnerTime>| {
            time.as_ref()
                .map(|time| json!({"day": time.day, "clock": time.clock}))
        };
        value["stays"] = Value::Array(
            view.stays
                .iter()
                .map(|stay| {
                    json!({
                        "day": stay.day,
                        "start": time(&stay.start),
                        "end": time(&stay.end),
                        "lasted": stay.lasted,
                        "kind": stay.kind,
                        "photos": stay.photos,
                    })
                })
                .collect(),
        );
    }
    value
}

pub(crate) async fn list(
    State(state): State<Arc<AppState>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    let journal_root = state.journal_root.clone();
    spawn_blocking_response(OwnerReadRole::MapPlaces, move || {
        match solstone_core_location::read_places(&journal_root, jiff::Timestamp::now()) {
            Ok(views) => Json(json!({
                "places": views.iter().map(|view| view_json(view, false, locale)).collect::<Vec<_>>(),
            }))
            .into_response(),
            Err(error) => read_error(locale, error),
        }
    })
    .await
}

pub(crate) async fn show(
    State(state): State<Arc<AppState>>,
    RoutePath(id): RoutePath<String>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    if !valid_id(&id) {
        return unknown_place(locale);
    }
    let journal_root = state.journal_root.clone();
    spawn_blocking_response(OwnerReadRole::MapPlace, move || {
        match solstone_core_location::read_place(&journal_root, &id, jiff::Timestamp::now()) {
            Ok(Some(view)) => Json(view_json(&view, true, locale)).into_response(),
            Ok(None) => unknown_place(locale),
            Err(error) => read_error(locale, error),
        }
    })
    .await
}

fn invalid_edit(locale: &str, detail_id: &str) -> Response {
    error_envelope(
        "invalid_place_edit",
        text(locale, "journal.window.map.response.edit.invalid"),
        text(locale, detail_id),
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}

/// Rename, call it home or work, or hide it. A field left out
/// stays as it is; an empty name or a null clears it.
pub(crate) async fn edit(
    State(state): State<Arc<AppState>>,
    RoutePath(id): RoutePath<String>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    if !valid_id(&id) {
        return unknown_place(locale);
    }
    let Ok(Value::Object(fields)) = serde_json::from_slice::<Value>(&body) else {
        return invalid_edit(locale, "journal.window.map.response.edit.body");
    };
    let name = match fields.get("name") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(name)) => Some(clean_name(name)),
        Some(_) => return invalid_edit(locale, "journal.window.map.response.edit.name"),
    };
    let alias = match fields.get("alias") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(alias)) if alias == "home" => Some(Some(Alias::Home)),
        Some(Value::String(alias)) if alias == "work" => Some(Some(Alias::Work)),
        Some(_) => return invalid_edit(locale, "journal.window.map.response.edit.alias"),
    };
    let hidden = match fields.get("hidden") {
        None => None,
        Some(Value::Bool(hidden)) => Some(*hidden),
        Some(_) => return invalid_edit(locale, "journal.window.map.response.edit.hidden"),
    };
    let journal_root = state.journal_root.clone();
    let found = PlaceStore::update(&journal_root, |store| {
        let Some(place) = store
            .places
            .iter_mut()
            .find(|place| place.id == id && !place.dormant)
        else {
            return false;
        };
        if let Some(name) = name {
            place.name = name;
        }
        if let Some(alias) = alias {
            place.alias = alias;
        }
        if let Some(hidden) = hidden {
            place.hidden = hidden;
        }
        true
    });
    match found {
        Ok(true) => {}
        Ok(false) => return unknown_place(locale),
        Err(error) => {
            return error_envelope(
                "place_edit_failed",
                text(locale, "journal.window.map.response.edit.failed"),
                store_detail(&error),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response();
        }
    }
    let result = solstone_core_location::read_place(&journal_root, &id, jiff::Timestamp::now());
    saved_response(result, locale)
}

// The update already succeeded. A failed refresh must not invite a second write.
pub(super) fn saved_response(
    result: Result<Option<PlaceView>, PlaceReadError>,
    locale: &str,
) -> Response {
    let (reason, detail) = match result {
        Ok(Some(view)) => return Json(view_json(&view, true, locale)).into_response(),
        Ok(None) => (
            "unknown_place",
            text(locale, "journal.window.map.response.place.unknown.detail"),
        ),
        Err(PlaceReadError::Store(error)) => ("places_unavailable", store_detail(&error)),
        Err(PlaceReadError::Area(error)) => ("area_names_unavailable", error.to_string()),
    };
    Json(json!({"saved": true, "reason_code": reason, "detail": detail})).into_response()
}

/// Sunday to Saturday around `day`, each with its visits and stays.
pub(crate) async fn week(
    State(state): State<Arc<AppState>>,
    RoutePath(day): RoutePath<String>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    if !valid_day(&day) {
        return invalid_day(locale);
    }
    let journal_root = state.journal_root.clone();
    spawn_blocking_response(OwnerReadRole::MapWeek, move || {
        let Some(date) = solstone_core_time::parse_day(&day) else {
            return invalid_day(locale);
        };
        let Some(sunday) = days_after(date, -i64::from(date.weekday().to_sunday_zero_offset()))
        else {
            return invalid_day(locale);
        };
        // The week and the weeks either side, or none when they leave the
        // calendar's range.
        let Some(keys) = (0..7)
            .map(|offset| days_after(sunday, offset).map(day_key))
            .collect::<Option<Vec<String>>>()
        else {
            return invalid_day(locale);
        };
        let (Some(previous), Some(next)) = (
            days_after(sunday, -7).map(day_key),
            days_after(sunday, 7).map(day_key),
        ) else {
            return invalid_day(locale);
        };
        let store = match PlaceStore::read_strict(&journal_root) {
            Ok(store) => store,
            Err(error) => return places_unavailable(locale, &error),
        };
        let views = match solstone_core_location::read_journal_days_with_unnamed_readings(
            &journal_root,
            &keys,
            &store,
        ) {
            Ok(views) => views,
            Err(error) => return names_unavailable(locale, error.to_string()),
        };
        let now = jiff::Timestamp::now();
        let lately = Lately::new(&journal_root, now);
        let mut payload =
            build_week_json(sunday, keys, views, &store, &lately, previous, next, locale);
        let now = now.to_zoned_datetime(solstone_core_journal_config::owner_zone(&journal_root));
        payload["now"] = json!({
            "day": day_key(now.date()),
            "clock": now.strftime("%H:%M").to_string(),
        });
        Json(payload).into_response()
    })
    .await
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_week_json(
    sunday: Date,
    keys: Vec<String>,
    views: Vec<solstone_core_location::DayLocation>,
    store: &PlaceStore,
    lately: &Lately<'_>,
    previous: String,
    next: String,
    locale: &str,
) -> Value {
    let mut days = Vec::new();
    for (key, view) in keys.into_iter().zip(views) {
        let lines = with_photos_folded(stop_lines(&view, store, lately), &view, store);
        let items = lines_json(&lines, store, locale);
        let mut day = json!({
            "day": key,
            "readings": view.readings(),
            "devices": view
                .devices
                .iter()
                .enumerate()
                .map(|(index, device)| {
                    let word = device.word_in(locale);
                    match view.distinguishing_device_name(index) {
                        Some(name) => format!("{word} ({name})"),
                        None => word,
                    }
                })
                .collect::<Vec<_>>(),
            "items": items,
        });
        super::say_unread(&mut day, &view);
        days.push(day);
    }
    json!({
        "start": day_key(sunday),
        "days": days,
        "previous": previous,
        "next": next,
    })
}

fn device_month_payload(
    view: &solstone_core_location::DayLocation,
    index: usize,
    device: &solstone_core_location::day::Device,
    locale: &str,
) -> Value {
    let hash = Sha256::digest(device.key.as_bytes());
    let hex_key = format!("{hash:064x}")[..8].to_string();
    json!({
        "key": hex_key,
        "word": device.word_in(locale),
        "word_key": device.word,
        "phrase": view.device_phrase_in(index, locale),
        "platform": device.platform.as_str(),
        "readings": device.readings,
        "interrupted_segments": device.interrupted_segments,
        "unreadable_lines": device.unreadable_lines,
        "unreadable_files": device.unreadable_files,
    })
}

fn lines_json(lines: &[Line], store: &PlaceStore, locale: &str) -> Vec<Value> {
    (lines.iter())
        .map(|line| line_json(line, store, locale))
        .collect()
}

/// The day's visits and stays, each stop once however many devices were there.
fn day_items(
    view: &solstone_core_location::DayLocation,
    store: &PlaceStore,
    lately: &Lately<'_>,
    locale: &str,
) -> Vec<Value> {
    lines_json(&stop_lines(view, store, lately), store, locale)
}

fn day_devices(view: &solstone_core_location::DayLocation, locale: &str) -> Vec<Value> {
    view.devices
        .iter()
        .enumerate()
        .map(|(index, device)| device_month_payload(view, index, device, locale))
        .collect()
}

/// A calendar month of visits and stays, framed by the days before and after.
pub(crate) async fn month(
    State(state): State<Arc<AppState>>,
    RoutePath(month): RoutePath<String>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    if !valid_month(&month) {
        return invalid_month(locale, StatusCode::BAD_REQUEST);
    }
    let journal_root = state.journal_root.clone();
    spawn_blocking_response(OwnerReadRole::MapMonth, move || {
        let year: i16 = match month[..4].parse() {
            Ok(y) => y,
            Err(_) => return invalid_month(locale, StatusCode::BAD_REQUEST),
        };
        let month_num: i8 = match month[4..6].parse() {
            Ok(m) => m,
            Err(_) => return invalid_month(locale, StatusCode::BAD_REQUEST),
        };
        let Ok(first_date) = Date::new(year, month_num, 1) else {
            return invalid_month(locale, StatusCode::BAD_REQUEST);
        };
        // The days either side, or none when they leave the calendar's range.
        let (Some(before_date), Some(next_date)) = (
            days_after(first_date, -1),
            days_after(first_date, i64::from(first_date.days_in_month())),
        ) else {
            return invalid_month(locale, StatusCode::BAD_REQUEST);
        };
        let before_day = day_key(before_date);
        let previous = month_key(before_date);

        let next = month_key(next_date);
        let after_day = day_key(next_date);

        let days_in_month = i64::from(first_date.days_in_month());

        let store = match PlaceStore::read_strict(&journal_root) {
            Ok(store) => store,
            Err(error) => return places_unavailable(locale, &error),
        };
        let tier = match solstone_core_location::area_tier() {
            Ok(tier) => tier,
            Err(error) => return names_unavailable(locale, error.to_string()),
        };

        // The day before, every day of the month, then the day after, in order,
        // so each day is read once.
        let mut keys = vec![before_day];
        keys.extend(
            (0..days_in_month)
                .filter_map(|offset| days_after(first_date, offset))
                .map(day_key),
        );
        keys.push(after_day);
        let views = match solstone_core_location::read_journal_days_with_unnamed_readings(
            &journal_root,
            &keys,
            &store,
        ) {
            Ok(views) => views,
            Err(e) => return names_unavailable(locale, e.to_string()),
        };
        let now = jiff::Timestamp::now();
        let lately = Lately::new(&journal_root, now);
        let today = day_key(
            now.to_zoned_datetime(solstone_core_journal_config::owner_zone(&journal_root))
                .date(),
        );
        Json(build_month_json(
            &journal_root,
            &month,
            previous,
            next,
            today,
            keys,
            views,
            tier,
            &store,
            &lately,
            locale,
        ))
        .into_response()
    })
    .await
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_month_json(
    journal_root: &Path,
    month: &str,
    previous: String,
    next: String,
    today: String,
    mut keys: Vec<String>,
    mut views: Vec<solstone_core_location::DayLocation>,
    tier: &solstone_core_location::AreaTier,
    store: &PlaceStore,
    lately: &Lately<'_>,
    locale: &str,
) -> Value {
    let after_view = views.pop().unwrap_or_default();
    let before_view = views.remove(0);
    keys.pop();
    keys.remove(0);
    let before_items = day_items(&before_view, store, lately, locale);
    let before_devices = day_devices(&before_view, locale);
    let after_items = day_items(&after_view, store, lately, locale);
    let after_devices = day_devices(&after_view, locale);

    let mut days = Vec::with_capacity(keys.len());
    let mut day_views = Vec::with_capacity(keys.len());
    let mut day_items_list = Vec::with_capacity(keys.len());

    for (day_key, view) in keys.into_iter().zip(views) {
        let items = day_items(&view, store, lately, locale);
        let devices = day_devices(&view, locale);
        let has_location = !view.entries.is_empty();

        let mut day = json!({
            "day": day_key,
            "has_location": has_location,
            "items": items,
            "devices": devices,
        });
        super::say_unread(&mut day, &view);
        days.push(day);
        day_items_list.push(items);
        day_views.push(view);
    }

    let mut place_ids = BTreeSet::new();
    let collect_places = |items: &[Value], set: &mut BTreeSet<String>| {
        for item in items {
            if let Some(id) = item
                .get("place_ref")
                .and_then(|pr| pr.get("id"))
                .and_then(|id| id.as_str())
            {
                set.insert(id.to_string());
            }
        }
    };
    collect_places(&before_items, &mut place_ids);
    for day_items in &day_items_list {
        collect_places(day_items, &mut place_ids);
    }
    collect_places(&after_items, &mut place_ids);

    let mut places = BTreeMap::new();
    for id in place_ids {
        if let Some(place) = store.get(&id) {
            places.insert(
                place.id.clone(),
                json!({
                    "id": place.id,
                    "lat": round(place.latitude),
                    "lon": round(place.longitude),
                }),
            );
        }
    }

    let mut seen_towns = BTreeSet::new();
    let mut towns = Vec::new();
    for (view, items) in day_views.iter().zip(&day_items_list) {
        if items.is_empty() {
            continue;
        }
        if let Some(records) = super::record_bounds(view, store) {
            let context = super::context_bounds(records);
            for town in tier.towns_in(context, 12) {
                let key = (
                    town.name.clone(),
                    (town.latitude * 100.0).round() as i64,
                    (town.longitude * 100.0).round() as i64,
                );
                if seen_towns.insert(key) {
                    towns.push(town_json(&town));
                }
            }
        }
    }

    let any_day_has_devices = !before_view.is_empty()
        || !after_view.is_empty()
        || day_views.iter().any(|v| !v.is_empty());
    let journal_has_location =
        any_day_has_devices || solstone_core_location::latest_location_day(journal_root).is_some();

    json!({
        "month": month,
        "previous": previous,
        "next": next,
        "today": today,
        "journal_has_location": journal_has_location,
        "days": days,
        "before": {
            "items": before_items,
            "devices": before_devices,
        },
        "after": {
            "items": after_items,
            "devices": after_devices,
        },
        "places": places,
        "towns": towns,
    })
}

/// The date `days` calendar days after `date`, or none outside the calendar's
/// range.
fn days_after(date: Date, days: i64) -> Option<Date> {
    date.checked_add(Span::new().try_days(days).ok()?).ok()
}

/// A compact month key, `YYYYMM`.
fn month_key(date: Date) -> String {
    let mut key = day_key(date);
    key.truncate(key.len() - 2);
    key
}
