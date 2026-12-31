// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The year app: one calendar year of what the journal holds, by day and by
//! each place and name by week.
//!
//! Everything here is a count of stored records or a date. Rows come back most
//! days first, which is a count too: nothing here judges what a memory is worth
//! or picks the ones that matter.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_location::places::PlaceStore;

use crate::asset_response;
use crate::year_threads::{ThreadsBasis, YearThreads};

#[derive(Clone)]
struct YearState {
    journal_root: PathBuf,
    fixed_now: Option<jiff::Timestamp>,
    threads: Arc<YearThreads>,
}

/// The year app's pages and its one read.
#[cfg_attr(not(test), allow(dead_code))]
pub fn router(journal_root: PathBuf) -> Router {
    router_with_clock(journal_root, None)
}

/// The year app's pages and its one read, with an optional fixed display clock.
pub fn router_with_clock(journal_root: PathBuf, fixed_now: Option<jiff::Timestamp>) -> Router {
    Router::new()
        .route("/app/year/", get(shell))
        .route("/app/year/workspace", get(workspace))
        .route("/app/year/static/{*rest}", get(static_file))
        .route("/app/year/api/view", get(view_route))
        .with_state(YearState {
            threads: Arc::new(YearThreads::new(journal_root.clone())),
            journal_root,
            fixed_now,
        })
}

async fn shell() -> Response {
    asset_response("/static/shell.html")
}

async fn workspace() -> Response {
    asset_response("/app/year/workspace")
}

async fn static_file(axum::extract::Path(rest): axum::extract::Path<String>) -> Response {
    asset_response(&format!("/app/year/static/{rest}"))
}

async fn view_route(
    State(state): State<YearState>,
    Query(query): Query<BTreeMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let locale = crate::window_catalog::request_locale(&headers);
    let year = query.get("year").cloned();
    if year.as_deref().is_some_and(|year| !is_year(year)) {
        return error_envelope(
            "invalid_year",
            crate::window_catalog::text(locale, "journal.window.year.year.invalid"),
            crate::window_catalog::text(locale, "journal.window.year.year.invalid.detail"),
            StatusCode::BAD_REQUEST,
        )
        .into_response();
    }
    // `part=days` is the days view's read: its counts and years, without the
    // places and names that only the threads view draws. Those read every
    // entity and every detection the journal holds, so the default view no
    // longer waits on them, and the threads view's answer is kept.
    let root = state.journal_root;
    let today = move |root: &Path| {
        let zone = solstone_core_journal_config::owner_zone(root);
        let now = state.fixed_now.unwrap_or_else(jiff::Timestamp::now);
        solstone_core_time::day_key(now.to_zoned_datetime(zone).date())
    };
    if query.get("part").map(String::as_str) != Some("days") {
        let after = query.get("after").cloned();
        return state.threads.answer(year, locale, after, today).await;
    }
    spawn_blocking_response(OwnerReadRole::YearView, move || {
        Json(year_view_part(
            &root,
            &today(&root),
            year.as_deref(),
            locale,
            false,
        ))
        .into_response()
    })
    .await
}

fn is_year(value: &str) -> bool {
    value.len() == 4 && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// One year of the journal. With no `year`, the latest year that holds a day
/// on or before `today`; with nothing held, today's year, empty. Days after
/// `today` are never counted.
///
/// The layers, places, and names are read for the year shown only. Years are
/// collected from the layers and (when listing threads) detected-name day
/// filenames first so opening one year never scans every earlier year's rows.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn year_view(root: &Path, today: &str, year: Option<&str>) -> Value {
    year_view_in(
        root,
        today,
        year,
        solstone_core_convey_http::window_catalog::ENGLISH,
    )
}

pub(crate) fn year_view_in(root: &Path, today: &str, year: Option<&str>, locale: &str) -> Value {
    year_view_part(root, today, year, locale, true)
}

/// The order of a section's rows: the ones on the most days of the year first,
/// then the ones that appear earliest, then by label. A row is its id or kind,
/// its label and its days.
fn most_days_first(
    a: &(String, String, Vec<String>),
    b: &(String, String, Vec<String>),
) -> std::cmp::Ordering {
    (b.2.len().cmp(&a.2.len()))
        .then_with(|| (a.2.first(), &a.1, &a.0).cmp(&(b.2.first(), &b.1, &b.0)))
}

fn merge_place_rows(
    places: Vec<(String, String, Vec<String>)>,
) -> Vec<(String, String, Vec<String>)> {
    // Distinct stops that resolve to the same display label (e.g. a shared area
    // fallback) combine into one row with their union of days so the list does
    // not repeat identical place labels with split week strips.
    let mut by_label: BTreeMap<String, (String, String, std::collections::BTreeSet<String>)> =
        BTreeMap::new();
    for (id, label, days) in places {
        if days.is_empty() {
            continue;
        }
        let key = label.trim().to_lowercase();
        let entry = by_label
            .entry(key)
            .or_insert_with(|| (id.clone(), label, std::collections::BTreeSet::new()));
        if id < entry.0 {
            entry.0 = id;
        }
        entry.2.extend(days);
    }
    let mut rows: Vec<(String, String, Vec<String>)> = by_label
        .into_values()
        .map(|(id, label, days)| (id, label, days.into_iter().collect()))
        .collect();
    rows.sort_by(most_days_first);
    rows
}

struct MergedName {
    display: String,
    type_counts: BTreeMap<String, usize>,
    days: std::collections::BTreeSet<String>,
}

fn merge_name_rows(
    names: Vec<(String, String, Vec<String>)>,
) -> Vec<(String, String, Vec<String>)> {
    // A name detected under several entity types combines under the type with
    // the most days (tie-breaking alphabetically) so the same name does not
    // fragment into duplicate rows across sections. A person and a place that
    // share a name are two things, so each keeps its own days.
    use solstone_core_entity_matching::{
        canonical_entity_type, entity_type_is_person, entity_type_is_place,
    };
    let people: std::collections::BTreeSet<String> = names
        .iter()
        .filter(|(entity_type, _, days)| {
            entity_type_is_person(Some(entity_type)) && !days.is_empty()
        })
        .map(|(_, name, _)| name.trim().to_lowercase())
        .collect();
    let mut by_name: BTreeMap<(String, bool), MergedName> = BTreeMap::new();
    for (entity_type, name, days) in names {
        if days.is_empty() {
            continue;
        }
        let name_key = name.trim().to_lowercase();
        let beside_a_person =
            entity_type_is_place(Some(&entity_type)) && people.contains(&name_key);
        let key = (name_key, beside_a_person);
        let count = days.len();
        let entry = by_name.entry(key).or_insert_with(|| MergedName {
            display: name,
            type_counts: BTreeMap::new(),
            days: std::collections::BTreeSet::new(),
        });
        let kind = canonical_entity_type(Some(&entity_type)).to_owned();
        *entry.type_counts.entry(kind).or_insert(0) += count;
        entry.days.extend(days);
    }
    let mut rows: Vec<(String, String, Vec<String>)> = by_name
        .into_values()
        .map(|merged| {
            let best_type = merged
                .type_counts
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
                .map(|(t, _)| t)
                .unwrap_or_default();
            (best_type, merged.display, merged.days.into_iter().collect())
        })
        .collect();
    rows.sort_by(most_days_first);
    rows
}

/// The view, with or without its threads (places and names). Without them,
/// `places` and `names` are empty, `threads` is false, and the years are the
/// ones the layers hold.
pub(crate) fn year_view_part(
    root: &Path,
    today: &str,
    year: Option<&str>,
    locale: &str,
    threads: bool,
) -> Value {
    if threads {
        return year_view_with_threads(root, today, year, locale).0;
    }
    read_view(root, today, year, locale, None).0
}

/// The view with its threads, and what tells later whether those may still be
/// shown.
pub(crate) fn year_view_with_threads(
    root: &Path,
    today: &str,
    year: Option<&str>,
    locale: &str,
) -> (Value, ThreadsBasis) {
    let store = PlaceStore::read_strict(root).inspect_err(|error| {
        log::warn!("year: places and names not listed: {error}");
    });
    read_view(root, today, year, locale, Some(store.ok().as_ref()))
}

/// The names of the places the owner hid from the map: they stay out of the
/// names too.
pub(crate) fn hidden_place_names(store: &PlaceStore) -> Vec<String> {
    store
        .places
        .iter()
        .filter(|place| place.hidden)
        .filter_map(|place| place.name.clone())
        .collect()
}

/// The years up to `today` with a day a layer counts or, for the threads, a
/// name is found on. A place's days are days its stays hold location, so the
/// location layer has them.
pub(crate) fn years_held(root: &Path, today: &str, threads: bool) -> BTreeSet<String> {
    let mut years = solstone_core_facets_web::activity_years(root, today);
    years.extend(solstone_core_facets_web::experience_years(root, today));
    years.extend(solstone_core_location::location_years(root, today));
    if threads {
        match solstone_core_facets::detected_name_years(root, today) {
            Ok(name_years) => years.extend(name_years),
            Err(error) => log::warn!("year: name years not listed: {error}"),
        }
    }
    years
}

/// The year shown when none was asked for: the latest held, else today's.
pub(crate) fn opening_year(years: &BTreeSet<String>, today: &str) -> String {
    years
        .last()
        .cloned()
        .unwrap_or_else(|| today.get(..4).unwrap_or_default().to_owned())
}

/// The view. `places` is the place store when the threads are wanted, itself
/// `None` when it couldn't be read: then no place is listed, and no name
/// either, because one could be that of a place the owner hid.
fn read_view(
    root: &Path,
    today: &str,
    year: Option<&str>,
    locale: &str,
    places: Option<Option<&PlaceStore>>,
) -> (Value, ThreadsBasis) {
    let threads = places.is_some();
    let store = places.flatten();
    let hidden_place_names = store.map(hidden_place_names).unwrap_or_default();
    let years = years_held(root, today, threads);
    let year = year.map_or_else(|| opening_year(&years, today), str::to_owned);
    let in_year = |day: &String| day.starts_with(&year);
    // Every day key in the year, up to today.
    let from = format!("{year}0000");
    let to = format!("{year}9999").min(today.to_owned());

    // Run independent reads for this year concurrently so the threads view
    // overlaps name detection, place resolution, and layer day counts instead
    // of stacking them serially.
    let (names_res, activities, experiences, location, places_res) = std::thread::scope(|scope| {
        let from_ref = from.as_str();
        let to_ref = to.as_str();
        let hidden_ref = &hidden_place_names;

        let h_names = store.map(|_| {
            scope.spawn(move || {
                solstone_core_facets::detected_name_days_with_basis(
                    root, from_ref, to_ref, hidden_ref,
                )
                .inspect_err(|error| log::warn!("year: names not listed: {error}"))
                .ok()
            })
        });
        // Places: what the map shows, less anything the owner hid from it.
        let h_places = store.map(|store| {
            scope.spawn(move || {
                let (places, basis) = solstone_core_location::place_days_with_basis(
                    root, store, from_ref, to_ref, locale,
                )
                .inspect_err(|error| log::warn!("year: places not listed: {error}"))
                .ok()?;
                let places = places
                    .into_iter()
                    .filter(|found| {
                        !found.place.hidden
                            && !store.hides(found.place.latitude, found.place.longitude)
                    })
                    .map(|found| (found.place.id, found.label, found.days))
                    .filter(|(_, _, days)| !days.is_empty())
                    .collect::<Vec<_>>();
                Some((places, basis))
            })
        });
        let h_activities = scope.spawn(move || {
            solstone_core_facets_web::activity_day_counts_between(root, from_ref, to_ref)
                .into_iter()
                .filter(|(_, count)| *count > 0)
                .map(|(day, count)| (day, count as u64))
                .collect::<BTreeMap<String, u64>>()
        });
        let h_experiences = scope.spawn(move || {
            solstone_core_facets_web::experience_day_counts_between(root, from_ref, to_ref)
                .into_iter()
                .filter(|(_, count)| *count > 0)
                .map(|(day, count)| (day, count as u64))
                .collect::<BTreeMap<String, u64>>()
        });
        let h_location = scope.spawn(move || {
            solstone_core_location::list_location_days_between(root, from_ref, to_ref)
                .into_iter()
                .collect::<BTreeMap<String, u64>>()
        });

        (
            h_names.and_then(|h| h.join().expect("year names thread")),
            h_activities.join().expect("year activities thread"),
            h_experiences.join().expect("year experiences thread"),
            h_location.join().expect("year location thread"),
            h_places.and_then(|h| h.join().expect("year places thread")),
        )
    });
    let names_unavailable = threads && names_res.is_none();
    let places_unavailable = threads && places_res.is_none();
    let (names, names_basis) = names_res.unzip();
    let (places, places_basis) = places_res.unzip();

    let place_rows = merge_place_rows(
        places
            .into_iter()
            .flatten()
            .map(|(id, label, days)| (id, label, days.into_iter().collect()))
            .collect(),
    );
    let name_rows = merge_name_rows(
        names
            .into_iter()
            .flatten()
            .map(|name| {
                let days = name.days.into_iter().filter(in_year).collect();
                (name.entity_type, name.name, days)
            })
            .filter(|(_, _, days): &(String, String, Vec<String>)| !days.is_empty())
            .collect(),
    );

    let view = json!({
        "year": year,
        "years": years,
        "today": today,
        "layers": {
            "experiences": experiences,
            "activities": activities,
            "location": location,
        },
        "places": place_rows
            .into_iter()
            .map(|(id, label, days)| json!({"id": id, "label": label, "days": days}))
            .collect::<Vec<_>>(),
        "names": name_rows
            .into_iter()
            .map(|(entity_type, name, days)| json!({"type": entity_type, "name": name, "days": days}))
            .collect::<Vec<_>>(),
        "places_unavailable": places_unavailable,
        "names_unavailable": names_unavailable,
        "threads": threads,
    });
    let basis = ThreadsBasis {
        names: names_basis,
        places: places_basis,
    };
    (view, basis)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::path::Path;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::{Value, json};
    use solstone_core_location::places::PlaceStore;
    use tower::ServiceExt;

    use super::{router, year_view};

    const LOCATION_HEADER: &str = r#"{"accuracy":"full","fix_count":2,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"full"}"#;

    fn facet(root: &Path, name: &str) {
        solstone_core_facets::create_facet(root, name, name, "", "", "", None).unwrap();
    }

    fn detect(root: &Path, facet: &str, day: &str, names: &[&str]) {
        let folder = root.join("facets").join(facet).join("entities");
        fs::create_dir_all(&folder).unwrap();
        let lines: String = names
            .iter()
            .map(|name| {
                format!(
                    "{}\n",
                    json!({"type": "Person", "name": name, "description": ""})
                )
            })
            .collect();
        fs::write(folder.join(format!("{day}.jsonl")), lines).unwrap();
    }

    /// A visit from the afternoon of `from` to that of `day`, where its report
    /// is kept.
    pub(crate) fn visit(root: &Path, from: &str, day: &str, lat: f64) {
        let iso = |day: &str| format!("{}-{}-{}", &day[..4], &day[4..6], &day[6..8]);
        let (from, to) = (iso(from), iso(day));
        let dir = root
            .join("chronicle")
            .join(day)
            .join("phone_location")
            .join("150000_300");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("location.jsonl"),
            format!(
                "{LOCATION_HEADER}\n{{\"arrival\":\"{from}T21:02:00Z\",\"departure\":\"{to}T22:40:00Z\",\"h_acc\":20,\"lat\":{lat},\"lon\":-105.0001,\"schema\":\"solstone.location.visit/1\"}}\n"
            ),
        )
        .unwrap();
    }

    /// A visit on each day at one spot, so the journal holds one place.
    pub(crate) fn visits(root: &Path, days: &[&str], lat: f64) {
        for day in days {
            visit(root, day, day, lat);
        }
        let mut reconciler = solstone_core_location::Reconciler::default();
        solstone_core_location::reconcile_journal(root, &mut reconciler).unwrap();
    }

    /// The view as read over the whole journal and then cut to the year: what
    /// [`year_view`] must answer for every journal and year.
    pub(super) fn whole_journal_view(root: &Path, today: &str, year: Option<&str>) -> Value {
        let held = |day: &str| day <= today;

        let activities: BTreeMap<String, u64> = solstone_core_facets_web::activity_day_counts(root)
            .into_iter()
            .filter(|(day, count)| held(day) && *count > 0)
            .map(|(day, count)| (day, count as u64))
            .collect();
        let experiences: BTreeMap<String, u64> =
            solstone_core_facets_web::experience_day_counts(root)
                .into_iter()
                .filter(|(day, count)| held(day) && *count > 0)
                .map(|(day, count)| (day, count as u64))
                .collect();
        let location: BTreeMap<String, u64> = solstone_core_location::list_location_days(root)
            .into_iter()
            .filter(|(day, _)| held(day))
            .collect();

        // Places: what the map shows, less anything the owner hid from it. A
        // hidden place's own name stays out of the names too.
        let store = solstone_core_location::places::PlaceStore::read(root);
        let hidden_place_names: Vec<String> = store
            .places
            .iter()
            .filter(|place| place.hidden)
            .filter_map(|place| place.name.clone())
            .collect();
        let (places, places_unavailable) =
            match solstone_core_location::read_places(root, jiff::Timestamp::now()) {
                Ok(views) => {
                    let places = views
                        .into_iter()
                        .filter(|view| {
                            !view.place.hidden
                                && !store.hides(view.place.latitude, view.place.longitude)
                        })
                        .map(|view| {
                            let days: BTreeSet<String> = view
                                .description
                                .days
                                .iter()
                                .filter(|day| held(day))
                                .cloned()
                                .collect();
                            (view.place.id.clone(), view.label(), days)
                        })
                        .collect::<Vec<_>>();
                    (places, false)
                }
                Err(error) => {
                    log::warn!("year: places not listed: {error}");
                    (Vec::new(), true)
                }
            };

        let mut years: BTreeSet<String> = BTreeSet::new();
        let mut note = |day: &str| {
            if let Some(year) = day.get(..4) {
                years.insert(year.to_owned());
            }
        };
        activities.keys().for_each(|day| note(day));
        experiences.keys().for_each(|day| note(day));
        location.keys().for_each(|day| note(day));
        for (_, _, days) in &places {
            days.iter().for_each(|day| note(day));
        }
        if let Ok(name_years) = solstone_core_facets::detected_name_years(root, today) {
            years.extend(name_years);
        }

        let year = year
            .map(str::to_owned)
            .or_else(|| years.last().cloned())
            .unwrap_or_else(|| today.get(..4).unwrap_or_default().to_owned());
        let in_year = |day: &String| day.starts_with(&year);
        let from = format!("{year}0000");
        let to = format!("{year}9999").min(today.to_owned());

        // Names: scoped to the requested year; when any hide can't be read, none are listed.
        let (names, names_unavailable) =
            match solstone_core_facets::detected_name_days(root, &from, &to, &hidden_place_names) {
                Ok(names) => (names, false),
                Err(error) => {
                    log::warn!("year: names not listed: {error}");
                    (Vec::new(), true)
                }
            };

        let place_rows = super::merge_place_rows(
            places
                .into_iter()
                .map(|(id, label, days)| (id, label, days.into_iter().filter(in_year).collect()))
                .filter(|(_, _, days): &(String, String, Vec<String>)| !days.is_empty())
                .collect(),
        );
        let name_rows = super::merge_name_rows(
            names
                .into_iter()
                .map(|name| {
                    let days = name.days.into_iter().filter(in_year).collect();
                    (name.entity_type, name.name, days)
                })
                .filter(|(_, _, days): &(String, String, Vec<String>)| !days.is_empty())
                .collect(),
        );

        let layer = |counts: BTreeMap<String, u64>| -> BTreeMap<String, u64> {
            counts.into_iter().filter(|(day, _)| in_year(day)).collect()
        };
        json!({
            "year": year,
            "years": years,
            "today": today,
            "layers": {
                "experiences": layer(experiences),
                "activities": layer(activities),
                "location": layer(location),
            },
            "places": place_rows
                .into_iter()
                .map(|(id, label, days)| json!({"id": id, "label": label, "days": days}))
                .collect::<Vec<_>>(),
            "names": name_rows
                .into_iter()
                .map(|(entity_type, name, days)| json!({"type": entity_type, "name": name, "days": days}))
                .collect::<Vec<_>>(),
            "places_unavailable": places_unavailable,
            "names_unavailable": names_unavailable,
            "threads": true,
        })
    }

    fn activity(root: &Path, facet: &str, day: &str, hidden: bool) {
        let folder = root.join("facets").join(facet).join("activities");
        fs::create_dir_all(&folder).unwrap();
        let row = json!({"id": "coding_090000_300", "activity": "coding", "segments": ["090000_300"], "title": "", "description": "", "details": "", "active_entities": [], "hidden": hidden, "source": "user", "edits": [], "created_at": 0});
        fs::write(folder.join(format!("{day}.jsonl")), format!("{row}\n")).unwrap();
    }

    #[test]
    fn each_year_reads_the_same_as_the_whole_journal_cut_to_it() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        facet(root, "work");
        facet(root, "home");
        // 2023 holds only a day folder and a hidden activity: not a year held.
        fs::create_dir_all(root.join("chronicle/20230105")).unwrap();
        activity(root, "work", "20230106", true);
        activity(root, "work", "20240301", false);
        activity(root, "home", "20251231", false);
        activity(root, "work", "20260115", false);
        activity(root, "work", "20261201", false);
        // One name spelled two ways, a name hidden in one facet, a name found
        // only after today, and the name of a place the owner hid.
        detect(root, "work", "20240302", &["ada wong", "Ben Okri"]);
        detect(
            root,
            "home",
            "20250102",
            &["Ada Wong", "Ben Okri", "Blue Door"],
        );
        detect(root, "work", "20250103", &["Cy Young"]);
        detect(root, "home", "20270101", &["Dee Ray"]);
        solstone_core_facets::hide_detected_name(root, "work", "Ben Okri").unwrap();
        // One stay runs from December 31 into the third recorded day after it.
        visit(root, "20241231", "20250103", 39.7527);
        visits(root, &["20250101", "20250102"], 39.7727);
        visits(root, &["20240610", "20251001"], 39.7527);
        visits(root, &["20251002", "20251003"], 39.7627);
        PlaceStore::update(root, |store| {
            for place in &mut store.places {
                if (place.latitude - 39.7627).abs() < 0.001 {
                    place.hidden = true;
                    place.name = Some("Blue Door".to_owned());
                }
            }
        })
        .unwrap();

        assert_eq!(
            year_view(root, "20261117", None)["years"],
            json!(["2024", "2025", "2026"])
        );
        let view = year_view(root, "20261117", Some("2024"));
        assert_eq!(view["places"][0]["days"], json!(["20240610", "20241231"]));
        let view = year_view(root, "20261117", Some("2025"));
        assert_eq!(view["places"].as_array().unwrap().len(), 1);
        assert!(!view.to_string().contains("Blue Door"));
        assert!(!view.to_string().contains("Ben Okri"));
        for year in [
            None,
            Some("2023"),
            Some("2024"),
            Some("2025"),
            Some("2026"),
            Some("2027"),
        ] {
            assert_eq!(
                year_view(root, "20261117", year).to_string(),
                whole_journal_view(root, "20261117", year).to_string(),
                "{year:?}"
            );
            // The days view's read carries the same counts, without threads.
            let full = year_view(root, "20261117", year);
            let days = super::year_view_part(
                root,
                "20261117",
                year,
                solstone_core_convey_http::window_catalog::ENGLISH,
                false,
            );
            assert_eq!(days["layers"], full["layers"], "{year:?}");
            assert_eq!(days["year"], full["year"], "{year:?}");
            assert_eq!(days["threads"], false);
            assert_eq!(days["places"], json!([]));
            assert_eq!(days["names"], json!([]));
        }
    }

    fn name_rows(view: &Value) -> Vec<(String, Vec<String>)> {
        view["names"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row["name"].as_str().unwrap().to_owned(),
                    row["days"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|day| day.as_str().unwrap().to_owned())
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn an_empty_journal_answers_today_s_year_with_nothing_held() {
        let root = tempfile::tempdir().unwrap();
        let view = year_view(root.path(), "20261117", None);
        assert_eq!(view["year"], "2026");
        assert_eq!(view["years"], json!([]));
        assert_eq!(view["names"], json!([]));
        assert_eq!(view["places"], json!([]));
        assert_eq!(view["names_unavailable"], false);
        assert_eq!(view["places_unavailable"], false);
    }

    #[test]
    fn the_latest_held_year_opens_and_days_after_today_are_not_counted() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(root.path(), "work", "20240305", &["Ada Wong"]);
        detect(root.path(), "work", "20250102", &["Ada Wong"]);
        detect(root.path(), "work", "20270101", &["Ada Wong"]);
        let view = year_view(root.path(), "20261117", None);
        assert_eq!(view["years"], json!(["2024", "2025"]));
        assert_eq!(view["year"], "2025");
        assert_eq!(
            name_rows(&view),
            [("Ada Wong".to_owned(), vec!["20250102".to_owned()])]
        );
        let earlier = year_view(root.path(), "20261117", Some("2024"));
        assert_eq!(
            name_rows(&earlier),
            [("Ada Wong".to_owned(), vec!["20240305".to_owned()])]
        );
    }

    #[test]
    fn rows_run_by_most_days_then_first_appearance_then_label() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        // Zed is found last and on the most days. Dee is on as many days as
        // Cy and Ben, and later.
        detect(root.path(), "work", "20250301", &["Cy Young", "Ben Okri"]);
        detect(root.path(), "work", "20250302", &["Zed Moss", "Dee Ray"]);
        detect(root.path(), "work", "20250303", &["Zed Moss"]);
        // Days in another year don't count for this one.
        detect(root.path(), "work", "20240303", &["Dee Ray", "Cy Young"]);
        detect(root.path(), "work", "20240304", &["Dee Ray", "Cy Young"]);
        let view = year_view(root.path(), "20261117", None);
        let order: Vec<String> = name_rows(&view).into_iter().map(|row| row.0).collect();
        assert_eq!(order, ["Zed Moss", "Ben Okri", "Cy Young", "Dee Ray"]);
        let row = |id: &str, days: &[&str]| {
            let days = days.iter().map(ToString::to_string).collect();
            (id.to_owned(), id.to_owned(), days)
        };
        let places = super::merge_place_rows(vec![
            row("later", &["20251001", "20251002"]),
            row("sooner", &["20250901", "20250902"]),
            row("most", &["20251005", "20251006", "20251007"]),
        ]);
        let order: Vec<&str> = places.iter().map(|row| row.0.as_str()).collect();
        assert_eq!(order, ["most", "sooner", "later"]);
    }

    #[test]
    fn unreadable_hides_list_no_names_and_say_so() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(root.path(), "work", "20250301", &["Ben Okri"]);
        solstone_core_facets::hide_detected_name(root.path(), "work", "Ada Wong").unwrap();
        let hidden = fs::read_dir(root.path().join("facets/work"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().contains("hidden"))
            })
            .expect("the hide wrote a file in the facet");
        fs::write(hidden, "{").unwrap();
        let view = year_view(root.path(), "20261117", Some("2025"));
        assert_eq!(view["names_unavailable"], true);
        assert_eq!(view["names"], json!([]));
    }

    #[test]
    fn a_place_is_listed_with_its_days_until_the_owner_hides_it() {
        let root = tempfile::tempdir().unwrap();
        visits(root.path(), &["20251001", "20251002"], 39.7527);
        let view = year_view(root.path(), "20261117", None);
        assert_eq!(view["places_unavailable"], false);
        let places = view["places"].as_array().unwrap();
        assert_eq!(places.len(), 1);
        assert_eq!(places[0]["days"], json!(["20251001", "20251002"]));
        assert_eq!(view["layers"]["location"].as_object().unwrap().len(), 2);

        let id = places[0]["id"].as_str().unwrap().to_owned();
        PlaceStore::update(root.path(), |store| {
            for place in &mut store.places {
                if place.id == id {
                    place.hidden = true;
                }
            }
        })
        .unwrap();
        let view = year_view(root.path(), "20261117", None);
        assert_eq!(view["places"], json!([]));
    }

    #[test]
    fn duplicate_place_labels_and_multi_type_names_collapse_into_one_row() {
        let places = super::merge_place_rows(vec![
            (
                "place_b".to_owned(),
                "near Denver, Colorado".to_owned(),
                vec!["20250201".to_owned(), "20250203".to_owned()],
            ),
            (
                "place_a".to_owned(),
                "near Denver, Colorado".to_owned(),
                vec!["20250110".to_owned(), "20250201".to_owned()],
            ),
            (
                "place_c".to_owned(),
                "home".to_owned(),
                vec!["20250105".to_owned()],
            ),
        ]);
        assert_eq!(places.len(), 2);
        assert_eq!(places[0].0, "place_a");
        assert_eq!(places[0].1, "near Denver, Colorado");
        assert_eq!(places[0].2, vec!["20250110", "20250201", "20250203"]);
        assert_eq!(places[1].0, "place_c");

        let names = super::merge_name_rows(vec![
            (
                "Person".to_owned(),
                "Solstone".to_owned(),
                vec!["20250104".to_owned()],
            ),
            (
                "Company".to_owned(),
                "Solstone".to_owned(),
                vec![
                    "20250102".to_owned(),
                    "20250103".to_owned(),
                    "20250104".to_owned(),
                ],
            ),
            (
                "Tool".to_owned(),
                "solstone".to_owned(),
                vec!["20250105".to_owned()],
            ),
        ]);
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].0, "Company");
        assert_eq!(names[0].1, "Solstone");
        assert_eq!(
            names[0].2,
            vec!["20250102", "20250103", "20250104", "20250105"]
        );
    }

    #[test]
    fn an_older_type_counts_with_the_type_it_means() {
        let row = |kind: &str, name: &str, days: &[&str]| {
            (
                kind.to_owned(),
                name.to_owned(),
                days.iter().map(|day| (*day).to_owned()).collect::<Vec<_>>(),
            )
        };
        let names = super::merge_name_rows(vec![
            // Three days as a company, however it was saved, beat two as a tool.
            row("Tool", "Harbor", &["20250101", "20250102"]),
            row("Organization", "Harbor", &["20250103", "20250104"]),
            row("Company", "Harbor", &["20250105"]),
            // No type is a person, so the city keeps its own days.
            row("", "Austin", &["20250201", "20250202"]),
            row("Place", "Austin", &["20250203"]),
        ]);
        assert_eq!(
            names,
            vec![
                row(
                    "Company",
                    "Harbor",
                    &["20250101", "20250102", "20250103", "20250104", "20250105"]
                ),
                row("Person", "Austin", &["20250201", "20250202"]),
                row("Place", "Austin", &["20250203"]),
            ]
        );
    }

    #[test]
    fn a_person_and_a_place_with_one_name_keep_their_own_days() {
        let row = |kind: &str, name: &str, days: &[&str]| {
            (
                kind.to_owned(),
                name.to_owned(),
                days.iter().map(|day| (*day).to_owned()).collect::<Vec<_>>(),
            )
        };
        let names = super::merge_name_rows(vec![
            row("Person", "Austin", &["20250104", "20250105", "20250106"]),
            row("Place", "austin", &["20250201", "20250202"]),
            // With no person of that name, a company and a place are one spot.
            row("Company", "Blue Bottle", &["20250301"]),
            row("Place", "Blue Bottle", &["20250302", "20250303"]),
        ]);
        assert_eq!(
            names,
            vec![
                row("Person", "Austin", &["20250104", "20250105", "20250106"]),
                row(
                    "Place",
                    "Blue Bottle",
                    &["20250301", "20250302", "20250303"]
                ),
                row("Place", "austin", &["20250201", "20250202"]),
            ]
        );
    }

    async fn get(root: &Path, uri: &str) -> (StatusCode, String) {
        let response = router(root.to_path_buf())
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn the_read_answers_a_year_and_refuses_what_is_not_one() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(root.path(), "work", "20250301", &["Ben Okri"]);
        let (status, body) = get(root.path(), "/app/year/api/view?year=2025").await;
        assert_eq!(status, StatusCode::OK);
        let view: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(view["year"], "2025");
        assert_eq!(name_rows(&view).len(), 1);

        for bad in ["25", "20255", "abcd", ""] {
            let (status, body) = get(root.path(), &format!("/app/year/api/view?year={bad}")).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
            let refusal: Value = serde_json::from_str(&body).unwrap();
            assert_eq!(refusal["reason_code"], "invalid_year", "{bad}");
        }
    }

    #[tokio::test]
    async fn the_page_its_workspace_and_its_script_are_served() {
        let root = tempfile::tempdir().unwrap();
        for path in [
            "/app/year/",
            "/app/year/workspace",
            "/app/year/static/year.js",
        ] {
            let (status, body) = get(root.path(), path).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            if path.ends_with("workspace") {
                assert!(body.contains("id=\"year-root\""), "{path}");
            }
        }
    }
}
