// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The overview: `/api/status`, `/api/recent` and `/api/index`'s coverage.
//!
//! These read directory listings, import summaries and bundle manifests, never
//! a window's contents, so they stay fast on a journal of any size.

use solstone_core_convey_http::window_catalog::{list_and, response_locale, strings, text};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::{RawQuery, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_format::content::body_hidden_days::{HiddenDays, read_hidden_days};

use crate::fmt::{count_label, days_through, month_abbr, parse_day, short_day, short_day_year};
use crate::listing::{BodyDays, DaySources, body_days, body_streams, window_count};
use crate::query::decoded_query_params;
use crate::router::unreadable_response;

const RECENT_DAY_LIMIT: usize = 14;
const RECENT_BATCH_LIMIT_CAP: usize = 100;

fn source_words(source: &str) -> &str {
    solstone_core_format::content::body_records::source_words(source)
}

fn source_item(source: &str, days: &[&String], locale: &str) -> Value {
    let first = days.first().map(|day| day.as_str());
    let last = days.last().map(|day| day.as_str());
    json!({
        "source": source,
        "name": source_words(source),
        "first_day": first,
        "first_label": first.and_then(|day| short_day_year(day, locale)),
        "last_day": last,
        "last_label": last.and_then(|day| short_day_year(day, locale)),
        "days": days.len(),
        "days_label": count_label(days.len() as u64, "journal.window.body.count.day", locale),
    })
}

/// Each source held, with its first and last day and how many days hold it.
fn source_items(days: &DaySources, locale: &str) -> Vec<Value> {
    body_streams()
        .iter()
        .filter_map(|(_, source)| {
            let held = days
                .iter()
                .filter(|(_, sources)| sources.contains(source))
                .map(|(day, _)| day)
                .collect::<Vec<_>>();
            (!held.is_empty()).then(|| source_item(source, &held, locale))
        })
        .collect()
}

fn coverage(days: &DaySources) -> Value {
    match (days.keys().next(), days.keys().next_back()) {
        (Some(start), Some(end)) => json!({"start": start, "end": end}),
        _ => Value::Null,
    }
}

fn grid_cell(
    day: &str,
    sources: Option<&BTreeSet<&'static str>>,
    earlier: Option<bool>,
    hidden: bool,
    locale: &str,
) -> Value {
    let date = short_day_year(day, locale).unwrap_or_default();
    if hidden {
        return json!({
            "day": day,
            "count": 0,
            "intensity": 0.0,
            "title": strings(locale, "journal.window.body.grid.hidden", [("date", &date)]),
            "earlier": false,
            "hidden": true,
        });
    }
    let count = sources.map_or(0, BTreeSet::len);
    let title = match sources {
        Some(sources) if sources.contains("garmin") => {
            let names: Vec<&str> = body_streams()
                .iter()
                .filter(|(_, key)| sources.contains(key))
                .map(|(_, key)| source_words(key))
                .collect();
            let joined = list_and(locale, &names);
            strings(
                locale,
                "journal.window.body.grid.source.list",
                [("date", &date), ("sources", joined.as_str())],
            )
        }
        Some(sources) => {
            let id = match (
                sources.contains("apple_health"),
                sources.contains("oura"),
                sources.contains("strava"),
            ) {
                (true, false, false) => "journal.window.body.grid.source.apple",
                (false, true, false) => "journal.window.body.grid.source.oura",
                (false, false, true) => "journal.window.body.grid.source.strava",
                (true, true, false) => "journal.window.body.grid.source.apple.oura",
                (true, false, true) => "journal.window.body.grid.source.apple.strava",
                (false, true, true) => "journal.window.body.grid.source.oura.strava",
                (true, true, true) => "journal.window.body.grid.source.all",
                (false, false, false) => "journal.window.body.grid.empty",
            };
            strings(locale, id, [("date", &date)])
        }
        None if earlier == Some(true) => {
            strings(locale, "journal.window.body.grid.held", [("date", &date)])
        }
        None if earlier.is_some() => strings(
            locale,
            "journal.window.body.grid.held.month",
            [("date", &date)],
        ),
        None => strings(locale, "journal.window.body.grid.empty", [("date", &date)]),
    };
    json!({
        "day": day,
        "count": count,
        "intensity": (count as f64 / body_streams().len() as f64).min(1.0),
        "title": title,
        "earlier": earlier.is_some() && sources.is_none(),
        "hidden": false,
    })
}

/// The grid runs over every day holding body data, the hidden ones too: a
/// hidden day's cell is how the owner reaches its unhide.
fn day_grid(root: &Path, days: &BodyDays, locale: &str) -> Vec<Value> {
    let held = || days.shown.keys().chain(&days.hidden);
    let (Some(first), Some(last)) = (
        held().min().and_then(|day| parse_day(day)),
        held().max().and_then(|day| parse_day(day)),
    ) else {
        return Vec::new();
    };
    let empty = days_through(first, last)
        .map(solstone_core_time::day_key)
        .filter(|day| !days.shown.contains_key(day) && !days.hidden.contains(day))
        .collect::<Vec<_>>();
    let earlier = solstone_core_location::old_imports::covered_days_among(
        root,
        empty.iter().map(String::as_str),
    );
    let first_weekday = solstone_core_journal_config::owner_week_start(root);
    (first.year()..=last.year())
        .map(|year| {
            let start = first.max(jiff::civil::date(year, 1, 1));
            let end = last.min(jiff::civil::date(year, 12, 31));
            let mut weeks = Vec::<Vec<Value>>::new();
            let lead = start.weekday().since(first_weekday).unsigned_abs();
            let mut week = vec![Value::Null; usize::from(lead)];
            for current in days_through(start, end) {
                let key = solstone_core_time::day_key(current);
                week.push(grid_cell(
                    &key,
                    days.shown.get(&key),
                    earlier.get(&key).copied(),
                    days.hidden.contains(&key),
                    locale,
                ));
                if week.len() == 7 {
                    weeks.push(std::mem::take(&mut week));
                }
            }
            if !week.is_empty() {
                week.resize(7, Value::Null);
                weeks.push(week);
            }
            json!({"year": year, "weeks": weeks, "month_labels": month_labels(&weeks, locale)})
        })
        .collect()
}

fn month_labels(weeks: &[Vec<Value>], locale: &str) -> Vec<Value> {
    let mut previous = None;
    weeks
        .iter()
        .enumerate()
        .filter_map(|(index, week)| {
            let day = week
                .iter()
                .find_map(|cell| cell.get("day").and_then(Value::as_str))?;
            let month = &day[4..6];
            (previous != Some(month)).then(|| {
                previous = Some(month);
                json!({"index": index, "label": month_abbr(month.parse().expect("month"), locale)})
            })
        })
        .collect()
}

/// The overview. A hidden day is left out of every count, the coverage and the
/// sources, and its cell says it's hidden.
pub(crate) fn build_status(root: &Path, locale: &str) -> Result<Value, String> {
    let hidden = read_hidden_days(root);
    let days = body_days(root, &hidden)?;
    Ok(json!({
        "coverage": coverage(&days.shown),
        "days": days.shown.len(),
        "sources": source_items(&days.shown, locale),
        "day_grid": day_grid(root, &days, locale),
        "imports": crate::audit::imports_section(root, locale),
        "hidden_unreadable": hidden == HiddenDays::Unreadable,
        // Some sources can only be brought in by a journal on a computer.
        "on_computer": !cfg!(any(target_os = "android", target_os = "ios")),
    }))
}

pub(crate) async fn status_route(
    State(root): State<Arc<PathBuf>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    match build_status(&root, locale) {
        Ok(payload) => Json(payload).into_response(),
        Err(error) => unreadable_response(locale, error),
    }
}

pub(crate) fn invalid_day_response(locale: &str) -> Response {
    error_envelope(
        "invalid_day",
        text(locale, "journal.window.body.error.day.invalid"),
        text(locale, "journal.window.body.error.day.detail"),
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}

fn invalid_limit_response(locale: &str, detail: String) -> Response {
    error_envelope(
        "invalid_request_value",
        text(locale, "journal.window.body.error.invalid.request"),
        detail,
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}

fn recent_days(
    root: &Path,
    days: &DaySources,
    before: &str,
    limit: usize,
    locale: &str,
) -> Result<Value, String> {
    let mut chosen = days
        .iter()
        .rev()
        .filter(|(day, _)| day.as_str() < before)
        .map(|(day, sources)| (day.clone(), sources.clone()))
        .take(limit + 1)
        .collect::<Vec<_>>();
    let has_more = chosen.len() > limit;
    chosen.truncate(limit);
    let days = chosen
        .into_iter()
        .map(|(day, sources)| {
            let windows = window_count(root, &day);
            let names = sources
                .iter()
                .map(|source| source_words(source))
                .collect::<Vec<_>>();
            json!({
                "day": day,
                "label": short_day(&day, locale),
                "sources": names,
                "windows": windows,
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({"days": days, "has_more": has_more}))
}

pub(crate) async fn recent_route(
    State(root): State<Arc<PathBuf>>,
    RawQuery(raw_query): RawQuery,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    let params = decoded_query_params(raw_query.as_deref().unwrap_or_default());
    let before = params.get("before").map_or("", String::as_str);
    if parse_day(before).is_none() {
        return invalid_day_response(locale);
    }
    let limit = match params.get("limit") {
        None => RECENT_DAY_LIMIT,
        Some(raw) => match raw.parse::<i64>() {
            Ok(limit) if limit < 1 => {
                return invalid_limit_response(
                    locale,
                    text(locale, "journal.window.body.error.limit.minimum"),
                );
            }
            Ok(limit) => (limit as usize).min(RECENT_BATCH_LIMIT_CAP),
            Err(_) => {
                return invalid_limit_response(
                    locale,
                    text(locale, "journal.window.body.error.limit.integer"),
                );
            }
        },
    };
    let days = match body_days(&root, &read_hidden_days(&root)) {
        Ok(days) => days.shown,
        Err(error) => return unreadable_response(locale, error),
    };
    match recent_days(&root, &days, before, limit, locale) {
        Ok(payload) => Json(payload).into_response(),
        Err(error) => unreadable_response(locale, error),
    }
}

/// `/api/index`: the journal's first and last day with windows, and each month's
/// days, from directory listings alone.
pub(crate) fn index_payload(days: &DaySources) -> Value {
    let mut months = BTreeMap::<String, u64>::new();
    for day in days.keys() {
        *months.entry(day[..6].to_owned()).or_insert(0) += 1;
    }
    json!({"coverage": coverage(days), "months": months})
}

/// `/api/stats/{month}`: each day's live windows, by name.
pub(crate) fn stats_payload(root: &Path, days: &DaySources, month: &str) -> Value {
    let days = days
        .keys()
        .filter(|day| day[..6] == *month)
        .map(|day| (day.clone(), window_count(root, day)))
        .collect::<BTreeMap<_, _>>();
    json!(days)
}

#[cfg(test)]
mod tests {
    use super::*;

    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use solstone_core_convey_http::window_catalog::{ENGLISH, list};
    use tower::ServiceExt;

    use crate::api_router;
    use crate::app_tests::{dated, reading, window};

    fn source_set(keys: &[&'static str]) -> BTreeSet<&'static str> {
        keys.iter().copied().collect()
    }

    fn isolation_counts(text: &str) -> (usize, usize) {
        (
            text.chars().filter(|&c| c == '\u{2068}').count(),
            text.chars().filter(|&c| c == '\u{2069}').count(),
        )
    }

    fn assert_in_order(haystack: &str, needles: &[&str], context: &str) {
        let mut cursor = 0;
        for needle in needles {
            let found = haystack[cursor..].find(needle).unwrap_or_else(|| {
                panic!("{context}: expected {needle:?} in order inside {haystack:?}")
            });
            cursor += found + needle.len();
        }
    }

    #[test]
    fn garmin_grid_cell_uses_localized_conjunction_and_preserves_order_and_brands() {
        let day = "20260110";
        let cases: &[(&[&'static str], &[&str], &str)] = &[
            (&["garmin"], &["Garmin"], "Jan 10, 2026 · Garmin"),
            (
                &["garmin", "apple_health"],
                &["Apple Health", "Garmin"],
                "Jan 10, 2026 · Apple Health and Garmin",
            ),
            (
                &["strava", "garmin"],
                &["Garmin", "Strava"],
                "Jan 10, 2026 · Garmin and Strava",
            ),
            (
                &["garmin", "oura", "apple_health"],
                &["Apple Health", "Oura", "Garmin"],
                "Jan 10, 2026 · Apple Health, Oura and Garmin",
            ),
            (
                &["strava", "garmin", "oura", "apple_health"],
                &["Apple Health", "Oura", "Garmin", "Strava"],
                "Jan 10, 2026 · Apple Health, Oura, Garmin and Strava",
            ),
        ];

        for &(keys, expected_names, expected_english) in cases {
            let sources = source_set(keys);

            // Independent English oracle (and unknown-locale fallback parity).
            for locale in [ENGLISH, "zz-ZZ"] {
                let cell = grid_cell(day, Some(&sources), None, false, locale);
                let title = cell["title"].as_str().unwrap();
                assert_eq!(title, expected_english, "locale={locale} keys={keys:?}");
                assert_eq!(
                    isolation_counts(title),
                    (0, 0),
                    "locale={locale} keys={keys:?}"
                );
                assert_eq!(cell["count"], keys.len());
            }

            // Isolating non-English locales with distinct conjunctions.
            for locale in ["de", "fr", "zh-Hans"] {
                let date = short_day_year(day, locale).unwrap();
                let cell = grid_cell(day, Some(&sources), None, false, locale);
                let title = cell["title"].as_str().unwrap();
                let expected = strings(
                    locale,
                    "journal.window.body.grid.source.list",
                    [
                        ("date", &date),
                        ("sources", &list_and(locale, expected_names)),
                    ],
                );
                assert_eq!(title, expected, "locale={locale} keys={keys:?}");
                assert_in_order(title, expected_names, &format!("{locale} {keys:?}"));
                let (open, close) = isolation_counts(title);
                assert_eq!(open, close, "unbalanced isolation in {locale}: {title:?}");
                assert!(open > 0, "expected isolation marks in {locale}: {title:?}");
                if keys.len() > 1 {
                    assert!(
                        !title.contains(" and "),
                        "English conjunction leaked into {locale}: {title:?}"
                    );
                    let comma_only = strings(
                        locale,
                        "journal.window.body.grid.source.list",
                        [("date", &date), ("sources", &list(locale, expected_names))],
                    );
                    assert_ne!(
                        title, comma_only,
                        "expected conjunction join rather than bare list in {locale}: {title:?}"
                    );
                }
            }

            // Korean drops isolation marks via join_korean while still localizing the list.
            let ko_date = short_day_year(day, "ko").unwrap();
            let ko_cell = grid_cell(day, Some(&sources), None, false, "ko");
            let ko_title = ko_cell["title"].as_str().unwrap();
            assert_eq!(
                ko_title,
                strings(
                    "ko",
                    "journal.window.body.grid.source.list",
                    [
                        ("date", &ko_date),
                        ("sources", &list_and("ko", expected_names))
                    ],
                )
            );
            assert_in_order(ko_title, expected_names, &format!("ko {keys:?}"));
            assert_eq!(isolation_counts(ko_title), (0, 0), "{ko_title:?}");
            if keys.len() > 1 {
                assert!(!ko_title.contains(" and "), "{ko_title:?}");
            }
        }
    }

    #[test]
    fn non_garmin_hidden_earlier_empty_and_unknown_cells_stay_unchanged() {
        let day = "20260110";
        let non_garmin: &[(&[&'static str], &str)] = &[
            (&["apple_health"], "journal.window.body.grid.source.apple"),
            (&["oura"], "journal.window.body.grid.source.oura"),
            (&["strava"], "journal.window.body.grid.source.strava"),
            (
                &["apple_health", "oura"],
                "journal.window.body.grid.source.apple.oura",
            ),
            (
                &["apple_health", "strava"],
                "journal.window.body.grid.source.apple.strava",
            ),
            (
                &["oura", "strava"],
                "journal.window.body.grid.source.oura.strava",
            ),
            (
                &["apple_health", "oura", "strava"],
                "journal.window.body.grid.source.all",
            ),
            (&["unknown"], "journal.window.body.grid.empty"),
        ];

        for locale in [ENGLISH, "de"] {
            let date = short_day_year(day, locale).unwrap();
            for &(keys, msg_id) in non_garmin {
                let sources = source_set(keys);
                let cell = grid_cell(day, Some(&sources), None, false, locale);
                assert_eq!(
                    cell["title"],
                    strings(locale, msg_id, [("date", &date)]),
                    "locale={locale} keys={keys:?}"
                );
                assert_eq!(cell["hidden"], false);
                assert_eq!(cell["earlier"], false);
            }

            let garmin_and_apple = source_set(&["apple_health", "garmin"]);
            let hidden = grid_cell(day, Some(&garmin_and_apple), None, true, locale);
            assert_eq!(hidden["hidden"], true);
            assert_eq!(hidden["count"], 0);
            assert_eq!(hidden["earlier"], false);
            assert_eq!(
                hidden["title"],
                strings(locale, "journal.window.body.grid.hidden", [("date", &date)])
            );

            let earlier_day = grid_cell(day, None, Some(true), false, locale);
            assert_eq!(earlier_day["earlier"], true);
            assert_eq!(
                earlier_day["title"],
                strings(locale, "journal.window.body.grid.held", [("date", &date)])
            );

            let earlier_month = grid_cell(day, None, Some(false), false, locale);
            assert_eq!(earlier_month["earlier"], true);
            assert_eq!(
                earlier_month["title"],
                strings(
                    locale,
                    "journal.window.body.grid.held.month",
                    [("date", &date)]
                )
            );

            let empty = grid_cell(day, None, None, false, locale);
            assert_eq!(empty["earlier"], false);
            assert_eq!(empty["count"], 0);
            assert_eq!(
                empty["title"],
                strings(locale, "journal.window.body.grid.empty", [("date", &date)])
            );
        }
    }

    #[test]
    fn day_grid_places_hidden_days_by_country_across_years() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        std::fs::create_dir(root.join("config")).unwrap();
        let mut days = BodyDays::default();
        days.hidden
            .extend(["20261231".to_owned(), "20270101".to_owned()]);
        for (region, thursday, friday) in [
            ("US", 4usize, 5usize),
            ("ES", 3, 4),
            ("EG", 5, 6),
            ("MV", 6, 0),
        ] {
            std::fs::write(
                root.join("config/journal.json"),
                json!({"identity": {"region": region}}).to_string(),
            )
            .unwrap();
            let grid = day_grid(root, &days, ENGLISH);
            assert_eq!(grid[0]["weeks"][0][thursday]["day"], "20261231");
            assert_eq!(grid[1]["weeks"][0][friday]["day"], "20270101");
            assert_eq!(grid[1]["weeks"][0][friday]["hidden"], true);
        }
    }

    #[tokio::test]
    async fn status_route_localizes_garmin_calendar_cell_for_request_locale() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();

        // Day 1: all four sources (Apple Health, Oura, Garmin, Strava).
        window(
            root,
            "20260110",
            "import.apple_health",
            "090000_3600",
            &[reading("r1", "2026-01-10 09:05:00 -0700")],
        );
        window(
            root,
            "20260110",
            "import.oura",
            "000000_86400",
            &[dated("d1", "20260110")],
        );
        let mut garmin_row = reading("g1", "2026-01-10 10:05:00 -0700");
        garmin_row.source = "garmin".to_owned();
        window(
            root,
            "20260110",
            "import.garmin",
            "100000_3600",
            &[garmin_row],
        );
        let strava_dir = root.join("chronicle/20260110/import.strava/070000_300");
        std::fs::create_dir_all(&strava_dir).unwrap();
        std::fs::write(
            strava_dir.join("workout.json"),
            json!({
                "schema": "solstone.import.strava.tile.v1",
                "activity_id": 9001,
                "tile": {"index": 0, "count": 1},
                "workout": {"name": "Morning Run", "type": "Run", "start": "2026-01-10T07:00:00-07:00", "elapsed_seconds": 1800}
            })
            .to_string(),
        )
        .unwrap();

        // Day 2: Garmin alone.
        let mut garmin_only = reading("g2", "2026-01-11 10:05:00 -0700");
        garmin_only.source = "garmin".to_owned();
        window(
            root,
            "20260111",
            "import.garmin",
            "100000_3600",
            &[garmin_only],
        );

        // Day 3: non-Garmin pair (Apple Health + Oura).
        window(
            root,
            "20260112",
            "import.apple_health",
            "090000_3600",
            &[reading("r2", "2026-01-12 09:05:00 -0700")],
        );
        window(
            root,
            "20260112",
            "import.oura",
            "000000_86400",
            &[dated("d2", "20260112")],
        );

        let fetch_cells = |locale: &'static str| async move {
            let response = api_router(root)
                .oneshot(
                    Request::get("/app/body/api/status")
                        .extension(ResponseLocale(locale))
                        .body(Body::empty())
                        .expect("request builds"),
                )
                .await
                .expect("router responds");
            assert_eq!(response.status(), StatusCode::OK);
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("response body reads");
            let payload: Value = serde_json::from_slice(&body).expect("JSON parses");
            let find_day = |day: &str| {
                payload["day_grid"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .flat_map(|year| year["weeks"].as_array().unwrap())
                    .flat_map(|week| week.as_array().unwrap())
                    .find(|cell| cell["day"] == day)
                    .unwrap()
                    .clone()
            };
            (
                find_day("20260110"),
                find_day("20260111"),
                find_day("20260112"),
            )
        };

        let (en_all, en_garmin, en_pair) = fetch_cells(ENGLISH).await;
        assert_eq!(
            en_all["title"],
            "Jan 10, 2026 · Apple Health, Oura, Garmin and Strava"
        );
        assert_eq!(en_garmin["title"], "Jan 11, 2026 · Garmin");
        assert_eq!(en_pair["title"], "Jan 12, 2026 · Apple Health and Oura");

        let (de_all, de_garmin, de_pair) = fetch_cells("de").await;
        let de_all_title = de_all["title"].as_str().unwrap();
        let de_date_10 = short_day_year("20260110", "de").unwrap();
        assert_eq!(
            de_all_title,
            strings(
                "de",
                "journal.window.body.grid.source.list",
                [
                    ("date", &de_date_10),
                    (
                        "sources",
                        &list_and("de", &["Apple Health", "Oura", "Garmin", "Strava"])
                    )
                ]
            )
        );
        assert!(!de_all_title.contains(" and "), "{de_all_title:?}");
        assert_in_order(
            de_all_title,
            &["Apple Health", "Oura", "Garmin", "Strava"],
            "de status route",
        );
        let (open, close) = isolation_counts(de_all_title);
        assert_eq!(open, close);
        assert!(open > 0);

        let de_date_11 = short_day_year("20260111", "de").unwrap();
        assert_eq!(
            de_garmin["title"],
            strings(
                "de",
                "journal.window.body.grid.source.list",
                [("date", &de_date_11), ("sources", "Garmin")]
            )
        );

        let de_date_12 = short_day_year("20260112", "de").unwrap();
        assert_eq!(
            de_pair["title"],
            strings(
                "de",
                "journal.window.body.grid.source.apple.oura",
                [("date", &de_date_12)]
            )
        );
    }
}
