// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native stats workspace and its read-only token-usage APIs.

use axum::{
    Extension, Json, Router, extract::Query, http::StatusCode, response::IntoResponse, routing::get,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    owner_read::{OwnerReadRole, spawn_blocking_response},
    window_catalog::{response_locale, text},
};
use std::path::{Path, PathBuf};

mod assets;
mod clock;
mod tokens;
pub use clock::Clock;

pub fn routes(journal_root: PathBuf, clock: Clock) -> Router {
    routes_with_talent_roots(journal_root, clock, None)
}

/// Use the native host's validated talent/apps directories when supplied.
/// Desktop callers without an embedded payload retain executable discovery.
pub fn routes_with_talent_roots(
    journal_root: PathBuf,
    clock: Clock,
    talent_roots: Option<(PathBuf, PathBuf)>,
) -> Router {
    let stats_root = journal_root.clone();
    let stats_clock = clock.clone();
    let usage_root = journal_root.clone();
    let usage_clock = clock.clone();
    let index_root = journal_root.clone();
    let month_root = journal_root.clone();
    Router::new()
        .route("/app/stats/", get(assets::shell))
        .route("/app/stats/workspace", get(assets::workspace))
        .route("/app/stats/static/{*name}", get(assets::static_asset))
        .route("/app/stats/background", get(assets::background))
        .route(
            "/app/stats/api/stats",
            get(
                move |query: Query<StatsQuery>, locale: Option<Extension<ResponseLocale>>| {
                    stats_data(
                        response_locale(locale),
                        stats_root.clone(),
                        stats_clock.clone(),
                        talent_roots.clone(),
                        query.view.as_deref() == Some("dashboard"),
                    )
                },
            ),
        )
        .route(
            "/app/stats/api/usage",
            get(move |query, locale: Option<Extension<ResponseLocale>>| {
                usage(
                    response_locale(locale),
                    usage_root.clone(),
                    usage_clock.clone(),
                    query,
                )
            }),
        )
        .route(
            "/app/stats/api/index",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                index(response_locale(locale), index_root.clone())
            }),
        )
        .route(
            "/app/stats/api/stats/{month}",
            get(
                move |axum::extract::Path(month), locale: Option<Extension<ResponseLocale>>| {
                    month_stats(response_locale(locale), month_root.clone(), month)
                },
            ),
        )
}

#[derive(Deserialize)]
struct StatsQuery {
    view: Option<String>,
}

#[derive(Deserialize)]
struct UsageQuery {
    day: Option<String>,
}

async fn usage(
    locale: &'static str,
    root: PathBuf,
    clock: Clock,
    Query(query): Query<UsageQuery>,
) -> axum::response::Response {
    let day = query.day.unwrap_or_else(|| {
        let zone = solstone_core_journal_config::owner_zone(&root);
        let local = clock.now().to_zoned_datetime(zone);
        format!("{:04}{:02}{:02}", local.year(), local.month(), local.day())
    });
    if !digits(&day, 8) {
        return StatsError::InvalidDay.response(locale);
    }
    spawn_blocking_response(OwnerReadRole::StatsUsage, move || {
        match tokens::aggregate(&root, &day) {
            Ok(value) => (StatusCode::OK, Json(value)).into_response(),
            Err(_) => StatsError::TokenRead.response(locale),
        }
    })
    .await
}
async fn index(locale: &'static str, root: PathBuf) -> axum::response::Response {
    spawn_blocking_response(
        OwnerReadRole::StatsIndex,
        move || match tokens::usage_stats(&root, None) {
            Ok(days) => {
                let mut months = Map::new();
                for (day, tokens) in days.as_object().expect("usage rows") {
                    let month = &day[..6];
                    let total = months.get(month).and_then(Value::as_f64).unwrap_or(0.0)
                        + tokens.as_f64().unwrap_or(0.0);
                    months.insert(month.to_owned(), json!(total));
                }
                let coverage = days
                    .as_object()
                    .and_then(|rows| rows.keys().min().zip(rows.keys().max()))
                    .map(|(start, end)| json!({"start":start,"end":end}))
                    .unwrap_or(Value::Null);
                (
                    StatusCode::OK,
                    Json(json!({"coverage":coverage,"months":months})),
                )
                    .into_response()
            }
            Err(_) => StatsError::TokenRead.response(locale),
        },
    )
    .await
}
async fn month_stats(
    locale: &'static str,
    root: PathBuf,
    month: String,
) -> axum::response::Response {
    if !digits(&month, 6) {
        return StatsError::InvalidMonth.response(locale);
    }
    spawn_blocking_response(
        OwnerReadRole::StatsMonthStats,
        move || match tokens::usage_stats(&root, Some(&month)) {
            Ok(value) => (StatusCode::OK, Json(value)).into_response(),
            Err(_) => StatsError::TokenRead.response(locale),
        },
    )
    .await
}

fn read_dashboard(root: &Path) -> Option<Value> {
    let path = root.join("stats-dashboard.json");
    let metadata = std::fs::symlink_metadata(&path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let bytes = solstone_core_journal_io::read_regular_file_capped(&path, metadata.len()).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    (value["schema_version"].as_u64() == Some(10)
        && value["days"].is_object()
        && value["day_count"].is_u64()
        && value["totals"].is_object()
        && value["tokens"].is_object()
        && value["talents"].is_object()
        && value["facets"].is_object()
        && value["heatmap"].is_array()
        && value["generated_at"]
            .as_str()
            .is_some_and(|s| s.parse::<jiff::Timestamp>().is_ok()))
    .then_some(value)
}

async fn stats_data(
    locale: &'static str,
    root: PathBuf,
    clock: Clock,
    talent_roots: Option<(PathBuf, PathBuf)>,
    dashboard: bool,
) -> axum::response::Response {
    spawn_blocking_response(OwnerReadRole::StatsData, move || {
        let utc_now = clock.now();
        let mut response = json!({"stats":{}});
        let path = match solstone_core_journal_io::resolve_journal_path(&root, "stats.json") {
            Ok(path) => path,
            Err(_) => {
                return StatsError::StatsRead.response(locale);
            }
        };
        // Existing journals can serve their last completed full report until the
        // first dashboard publication. Neither path walks chronicle on a read.
        let compact = if dashboard { read_dashboard(&root) } else { None };
        if let Some(compact) = compact {
            response["stats"] = compact;
        } else if path.is_file() {
            let text = match solstone_core_journal_io::read_text(&path, String::new()) {
                Ok(text) => text,
                Err(_) => {
                    return StatsError::StatsRead.response(locale);
                }
            };
            let stats = match serde_json::from_str::<Value>(&text) {
                Ok(value) => value,
                Err(_) => {
                    return StatsError::StatsRead.response(locale);
                }
            };
            if let Ok(mtime) = std::fs::metadata(&path)
                .and_then(|meta| meta.modified())
                .and_then(|time| {
                    time.duration_since(std::time::UNIX_EPOCH)
                        .map_err(std::io::Error::other)
                })
                .map(|value| value.as_secs_f64())
            {
                response["file_mtime"] = json!(mtime);
            }
            response["stats"] = stats;
        }

        // A health publication can be newer than the chart observations.
        // Keep its age with the verdict and the chart time with the charts.
        let mut health = if dashboard {
            solstone_core_system_health::read_health_observation(&root).ok()
        } else {
            None
        };
        let gen_at = if dashboard {
            if let Some(obj) = response["stats"].as_object_mut() {
                if let Some(backlog) = health.as_mut().and_then(|value| value.get_mut("backlog")) {
                    obj.insert("backlog".to_owned(), backlog.take());
                } else {
                    obj.remove("backlog");
                }
            }
            health.as_ref()
                .and_then(|value| value.get("generated_at"))
                .and_then(Value::as_str)
        } else {
            response["stats"].get("generated_at").and_then(Value::as_str)
        };
        let bl_obj = response["stats"].get("backlog").and_then(Value::as_object);
        let zone = solstone_core_journal_config::owner_zone(&root);
        let owner_local = utc_now.to_zoned_datetime(zone).datetime();
        let not_yet = solstone_core_system_health::summary_not_yet(&root, owner_local);
        let eval = match not_yet {
            Some(not_yet) => solstone_core_system_health::not_yet_evaluation_in(not_yet, locale),
            None => solstone_core_system_health::evaluate_backlog_status_in(bl_obj, gen_at, utc_now, owner_local, locale),
        };
        let uses_own_api_key = solstone_core_journal_config::read_journal_config(&root)
            .ok()
            .and_then(|read| read.config)
            .and_then(|cfg| {
                cfg.get("providers")
                    .and_then(Value::as_object)
                    .and_then(|providers| providers.get("active"))
                    .and_then(Value::as_object)
                    .and_then(|active| active.get("provider"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .map(str::to_owned)
            })
            .is_some_and(|provider| matches!(provider.as_str(), "anthropic" | "google" | "openai"));
        if let Some(stats_map) = response.get_mut("stats").and_then(Value::as_object_mut) {
            stats_map.insert("uses_own_api_key".to_owned(), json!(uses_own_api_key));
            stats_map.insert(
                "journal_status".to_owned(),
                json!({
                    "verdict": eval.verdict,
                    "not_yet": not_yet.map(solstone_core_system_health::NotYet::as_str),
                    "freshness": eval.freshness.as_str(),
                    "pending_days": eval.pending_days,
                    "oldest_pending_day": eval.oldest_pending_day,
                    "unfinished_activities": eval.unfinished_activities,
                    "copy": {
                        "unfinished_template_one": text(locale, solstone_core_system_health::UNFINISHED_TEMPLATE_ONE_ID),
                        "unfinished_template_many_one_day": text(locale, solstone_core_system_health::UNFINISHED_TEMPLATE_MANY_ONE_DAY_ID),
                        "unfinished_template_many_days": text(locale, solstone_core_system_health::UNFINISHED_TEMPLATE_MANY_DAYS_ID),
                    },
                }),
            );
        }

        if !eval.days_awaiting_their_night.is_empty() {
            response["stats"]["journal_status"]["days_awaiting_their_night"] =
                json!(eval.days_awaiting_their_night);
        }

        // A stuck day reads the same reason here as on /app/health: one mapping,
        // applied at serve time so an older stats file reads correctly too.
        if let Some(days) = response["stats"]
            .get_mut("backlog")
            .and_then(|backlog| backlog.get_mut("days"))
            .and_then(Value::as_array_mut)
        {
            for day in days.iter_mut().filter_map(Value::as_object_mut) {
                let copy = solstone_core_system_health::backlog_day_reason_copy_in(day, locale);
                day.insert("reason_copy".to_owned(), json!(copy));
            }
        }

        // The owner named these facets; the raw storage slug is not their name.
        // Same source the thinking app's talent-runs facet filter already reads
        // from, so the two surfaces agree on one facet's display name (G2-35).
        let (titles, colors) = facet_titles_and_colors(&root);
        response["facet_titles"] = titles;
        response["facet_colors"] = colors;
        // A mac has no `journal` on its PATH, so the page names the journal app's
        // admin terminal wherever it asks the owner to run one.
        if cfg!(target_os = "macos") {
            response["admin_terminal"] = json!(true);
        }
        if dashboard {
            return (StatusCode::OK, Json(response)).into_response();
        }
        let Some((talent_root, apps_root)) = talent_roots.or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|executable| {
                    executable.parent().and_then(
                        solstone_core_journal::resolve_installation_root_from_executable_dir,
                    )
                })
                .map(|root| (root.join("solstone/talent"), root.join("solstone/apps")))
        }) else {
            return StatsError::StatsRead.response(locale);
        };
        let overrides = solstone_core_talent_config::read_talent_overrides(&root)
            .ok()
            .flatten();
        let configs = match solstone_core_talent_config::load_talent_configs(
            &talent_root,
            &apps_root,
            overrides.as_ref(),
            solstone_core_talent_config::TalentFilter {
                r#type: Some("generate"),
                schedule: None,
                include_disabled: false,
            },
        ) {
            Ok(configs) => configs,
            Err(_) => {
                return StatsError::StatsRead.response(locale);
            }
        };
        let generators = configs
            .into_iter()
            .map(|config| (config.key, Value::Object(config.metadata)))
            .collect::<Map<_, _>>();
        response["generators"] = Value::Object(generators);
        (StatusCode::OK, Json(response)).into_response()
    })
    .await
}
/// Facet display names and colors, keyed by the same slug the stats corpus
/// counts by. A missing or unreadable declaration is skipped, not fabricated —
/// the client falls back to the raw slug when a title isn't in its map, and to
/// the chart's own colors when a color isn't.
fn facet_titles_and_colors(root: &Path) -> (Value, Value) {
    let names = solstone_core_facets::list_declared_facet_names(root).unwrap_or_default();
    let mut titles = Map::new();
    let mut colors = Map::new();
    for name in names {
        let Ok(Some(facet)) = solstone_core_facets::read_facet_declaration(root, &name) else {
            continue;
        };
        if !facet.color.is_empty() {
            colors.insert(name.clone(), json!(facet.color));
        }
        if !facet.title.is_empty() {
            titles.insert(name, json!(facet.title));
        }
    }
    (Value::Object(titles), Value::Object(colors))
}
fn digits(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|byte| byte.is_ascii_digit())
}
enum StatsError {
    InvalidDay,
    InvalidMonth,
    StatsRead,
    TokenRead,
}

impl StatsError {
    fn response(self, locale: &str) -> axum::response::Response {
        let (status, reason_code, error, detail) = match self {
            Self::InvalidDay => (
                StatusCode::BAD_REQUEST,
                "invalid_day",
                "journal.window.stats.response.invalid.day.error",
                "journal.window.stats.response.invalid.day.detail",
            ),
            Self::InvalidMonth => (
                StatusCode::BAD_REQUEST,
                "invalid_month",
                "journal.window.stats.response.invalid.month.error",
                "journal.window.stats.response.invalid.month.detail",
            ),
            Self::StatsRead => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "file_read_failed",
                "journal.window.stats.response.read.failed.error",
                "journal.window.stats.response.read.stats.detail",
            ),
            Self::TokenRead => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "file_read_failed",
                "journal.window.stats.response.read.failed.error",
                "journal.window.stats.response.read.token.detail",
            ),
        };
        (
            status,
            Json(json!({
                "error": text(locale, error),
                "reason_code": reason_code,
                "detail": text(locale, detail),
            })),
        )
            .into_response()
    }
}

#[cfg(test)]
mod acceptance_tests;
#[cfg(test)]
mod corpus;
