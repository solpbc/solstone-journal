// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only Thinking routes retained from the Python Sol application.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use axum::Json;
use axum::extract::{Extension, Path as AxumPath, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_facets::{list_declared_facet_names, read_facet_declaration};
use solstone_core_facets_web::date_nav_index;
use solstone_core_journal_config::{owner_zone, read_journal_config};
use solstone_core_journal_io::cortex_use::{CortexUseCandidateRead, parse_cortex_use_request};
use solstone_core_journal_io::is_day_key;
use solstone_core_journal_io::paths::resolve_journal_path;
use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_generation;
use solstone_core_system::catchup::updated_days;
use solstone_core_talent_cli::compose_talent;
use solstone_core_talent_config::{
    TalentConfig, TalentFilter, get_output_path, load_talent_configs,
};

use crate::JournalRoot;

#[derive(Clone)]
pub(crate) struct TalentRoots {
    talent_root: PathBuf,
    apps_root: PathBuf,
    templates_dir: PathBuf,
}

impl TalentRoots {
    pub(crate) fn production() -> Result<Self, String> {
        let executable = std::env::current_exe()
            .map_err(|error| format!("could not inspect current executable: {error}"))?;
        let directory = executable.parent().ok_or_else(|| {
            format!(
                "could not locate packaged talent roots from the current executable {}",
                executable.display()
            )
        })?;
        Self::from_executable_dir(directory)
    }

    pub(crate) fn from_executable_dir(directory: &Path) -> Result<Self, String> {
        solstone_core_journal::resolve_installation_root_from_executable_dir(directory)
            .map(Self::from_root)
            .ok_or_else(|| solstone_core_journal::describe_installation_root_miss(directory))
    }

    pub(crate) fn from_payload_root(root: &Path) -> Result<Self, String> {
        let root = fs::canonicalize(root).map_err(|e| format!("packaged payload: {e}"))?;
        for anchor in [
            "solstone/talent/journal/contract/bundle.json",
            "solstone/think/contract/layout.json",
            "solstone/think/templates/segment_preamble.md",
        ] {
            if !root.join(anchor).is_file() {
                return Err(format!("packaged payload missing {anchor}"));
            }
        }
        for directory in [
            "solstone/talent",
            "solstone/apps",
            "solstone/think/templates",
        ] {
            if !root.join(directory).is_dir() {
                return Err(format!("packaged payload missing {directory}"));
            }
        }
        Ok(Self::from_root(root))
    }

    fn from_root(root: PathBuf) -> Self {
        Self {
            talent_root: root.join("solstone/talent"),
            apps_root: root.join("solstone/apps"),
            templates_dir: root.join("solstone/think/templates"),
        }
    }

    pub(crate) fn config_directories(&self) -> (PathBuf, PathBuf) {
        (self.talent_root.clone(), self.apps_root.clone())
    }

    #[cfg(test)]
    fn explicit(talent_root: PathBuf, apps_root: PathBuf, templates_dir: PathBuf) -> Self {
        Self {
            talent_root,
            apps_root,
            templates_dir,
        }
    }
}

pub(crate) async fn api_talents_day(
    AxumPath(day): AxumPath<String>,
    Query(query): Query<BTreeMap<String, String>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(roots): Extension<Arc<TalentRoots>>,
) -> Response {
    if !is_day_key(&day) {
        return error(
            "invalid_day",
            "that day couldn't be used.",
            "Invalid day format",
            StatusCode::BAD_REQUEST,
        );
    }
    let facet = query.get("facet").cloned();
    spawn_blocking_response(OwnerReadRole::ThinkingTalentsDay, move || {
        let overrides = match journal_config(&journal.0) {
            Ok(config) => config
                .get("talent_overrides")
                .and_then(Value::as_object)
                .cloned(),
            Err(detail) => return talent_failure(detail),
        };
        let configs = match load_talent_configs(
            &roots.talent_root,
            &roots.apps_root,
            overrides.as_ref(),
            TalentFilter {
                r#type: None,
                schedule: None,
                include_disabled: true,
            },
        ) {
            Ok(configs) => configs,
            Err(detail) => return talent_failure(detail),
        };
        Json(json!({
            "uses": uses_for_day(&journal.0, &day, facet.as_deref()),
            "talents": talent_metadata(configs),
            "facets": facets(&journal.0),
        }))
        .into_response()
    })
    .await
}

pub(crate) async fn api_agent_run(
    AxumPath(use_id): AxumPath<String>,
    Query(query): Query<BTreeMap<String, String>>,
    headers: axum::http::HeaderMap,
    Extension(journal): Extension<Arc<JournalRoot>>,
) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingRun, move || {
        let talents = journal.0.join("talents");
        let Some((path, active)) = find_run_file(&talents, &use_id) else {
            return error(
                "talent_not_found",
                "that run couldn't be found.",
                format!("run {use_id} not found"),
                StatusCode::NOT_FOUND,
            );
        };
        if active {
            return error(
                "talent_run_pending",
                "that run hasn't finished yet.",
                "",
                StatusCode::ACCEPTED,
            );
        }
        match read_run(&path, &journal.0, &use_id) {
            Ok(mut run) => {
                if query
                    .get("presentation")
                    .is_some_and(|view| view == "owner")
                {
                    let locale = crate::window_catalog::request_locale(&headers);
                    if locale != "en-US" {
                        present_daily_error(&mut run, &journal.0, &use_id, locale);
                    }
                    if let (Some(name), Some(day)) = (run["name"].as_str(), run["day"].as_str())
                        && let Some(read) = solstone_core_home::account_run::run_read(
                            &journal.0, name, day, &use_id,
                        )
                    {
                        run["read"] = read;
                    }
                    return ([(axum::http::header::VARY, "X-Solstone-Locale")], Json(run))
                        .into_response();
                }
                Json(run).into_response()
            }
            Err(RunError::Malformed) => error(
                "talent_run_malformed",
                "that run couldn't be read.",
                format!("run {use_id} couldn't be read"),
                StatusCode::INTERNAL_SERVER_ERROR,
            ),
            Err(RunError::Operation(detail)) => talent_failure(detail),
        }
    })
    .await
}

pub(crate) async fn api_output_file(
    AxumPath((day, path)): AxumPath<(String, String)>,
    Query(query): Query<BTreeMap<String, String>>,
    headers: axum::http::HeaderMap,
    Extension(journal): Extension<Arc<JournalRoot>>,
) -> Response {
    if !is_day_key(&day) {
        return error(
            "invalid_day",
            "that day couldn't be used.",
            "Invalid day format",
            StatusCode::BAD_REQUEST,
        );
    }
    spawn_blocking_response(OwnerReadRole::ThinkingOutput, move || {
        let canonical_root = match fs::canonicalize(&journal.0) {
            Ok(root) => root,
            Err(error) => return talent_failure(error.to_string()),
        };
        // The run API returns one coordinate: a journal-relative output path.
        let candidate = match resolve_journal_path(&journal.0, &path) {
            Ok(path) => path,
            Err(_) => return invalid_path(),
        };
        let resolved = match fs::canonicalize(&candidate) {
            Ok(path) => path,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return file_not_found(),
            Err(error) => return file_read_failed(error.to_string()),
        };
        // Output fetch deliberately resolves symlinks: in-journal cross-day links are
        // readable, but any link escaping the journal is refused before its contents leak.
        if !resolved.starts_with(&canonical_root) {
            return invalid_path();
        }
        if !resolved.is_file() {
            return file_not_found();
        }
        if is_facet_news_path(Path::new(&path))
            || candidate
                .strip_prefix(&journal.0)
                .is_ok_and(is_facet_news_path)
            || resolved
                .strip_prefix(&canonical_root)
                .is_ok_and(is_facet_news_path)
            || is_under_facet_newsletter(Path::new(&path))
            || candidate
                .strip_prefix(&journal.0)
                .is_ok_and(is_under_facet_newsletter)
            || resolved
                .strip_prefix(&canonical_root)
                .is_ok_and(is_under_facet_newsletter)
        {
            return file_not_found();
        }
        let content = match fs::read_to_string(&resolved) {
            Ok(content) => content,
            Err(_) => return file_read_failed("Could not read file"),
        };
        let format = if resolved
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        {
            "json"
        } else {
            "md"
        };
        let owner_view = query.get("presentation").is_some_and(|v| v == "owner");
        let display = (format == "md" && owner_view)
            .then(|| {
                solstone_core_format::stored_markdown::project_talent_output(
                    &canonical_root,
                    &resolved,
                    &content,
                    crate::window_catalog::request_locale(&headers),
                )
            })
            .flatten();
        let mut result = json!({"content": content, "format": format, "filename": resolved.file_name().and_then(|name| name.to_str()).unwrap_or_default()});
        if let Some(display) = display {
            result["display_content"] = display.into();
        }
        if owner_view {
            (
                [(axum::http::header::VARY, "X-Solstone-Locale")],
                Json(result),
            )
                .into_response()
        } else {
            Json(result).into_response()
        }
    })
    .await
}

pub(crate) async fn api_preview_prompt(
    AxumPath(name): AxumPath<String>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(roots): Extension<Arc<TalentRoots>>,
) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingPreview, move || {
        let overrides = match journal_config(&journal.0) {
            Ok(config) => config
                .get("talent_overrides")
                .and_then(Value::as_object)
                .cloned(),
            Err(detail) => return talent_failure(detail),
        };
        let config = match load_talent_configs(
            &roots.talent_root,
            &roots.apps_root,
            overrides.as_ref(),
            TalentFilter {
                r#type: None,
                schedule: None,
                include_disabled: true,
            },
        ) {
            Ok(configs) => configs.into_iter().find(|config| config.key == name),
            Err(detail) => return talent_failure(detail),
        };
        let Some(config) = config else {
            return error(
                "talent_not_found",
                "that run couldn't be found.",
                format!("no run kind named '{name}'"),
                StatusCode::NOT_FOUND,
            );
        };
        let composed = match compose_talent(&config, &journal.0, &roots.templates_dir, None) {
            Ok(composed) => composed,
            Err(detail) => return talent_failure(detail),
        };
        let system_instruction = string_value(&composed, "system_instruction");
        let extra_context = string_value(&composed, "extra_context");
        let user_instruction = string_value(&composed, "user_instruction");
        let mut sections = Vec::new();
        if !system_instruction.is_empty() {
            sections.push(format!("## System Instruction\n\n{system_instruction}"));
        }
        if !extra_context.is_empty() {
            sections.push(format!("## Context\n\n{extra_context}"));
        }
        if !user_instruction.is_empty() {
            sections.push(format!("## Instructions\n\n{user_instruction}"));
        }
        Json(json!({
            "name": name,
            "title": composed
                .get("title")
                .cloned()
                .unwrap_or_else(|| Value::String(config.key.clone())),
            "full_prompt": sections.join("\n\n"),
            "multi_facet": composed.get("multi_facet").and_then(Value::as_bool).unwrap_or(false),
        }))
        .into_response()
    })
    .await
}

pub(crate) async fn api_index(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingIndex, move || {
        let counts = talent_use_counts(&journal.0, None)
            .into_iter()
            .map(|(day, facets)| (day, facets.values().sum()))
            .collect::<BTreeMap<_, usize>>();
        Json(date_nav_index(&counts)).into_response()
    })
    .await
}

pub(crate) async fn api_stats(
    AxumPath(month): AxumPath<String>,
    Extension(journal): Extension<Arc<JournalRoot>>,
) -> Response {
    if !month_key(&month) {
        return error(
            "invalid_month",
            "that month couldn't be used.",
            "Invalid month format, expected YYYYMM",
            StatusCode::BAD_REQUEST,
        );
    }
    spawn_blocking_response(OwnerReadRole::ThinkingMonthStats, move || {
        Json(json!(talent_use_counts(&journal.0, Some(&month)))).into_response()
    })
    .await
}

pub(crate) async fn api_badge_count(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingBadgeCount, move || {
        let zone = owner_zone(&journal.0);
        let today =
            solstone_core_time::day_key(jiff::Timestamp::now().to_zoned_datetime(zone).date());
        let count = failed_count_for_day(&journal.0, &today);
        Json(json!({"count": count})).into_response()
    })
    .await
}

pub(crate) async fn api_updated_days(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingUpdatedDays, move || {
        let zone = owner_zone(&journal.0);
        let now = jiff::Timestamp::now();
        let today = solstone_core_time::day_key(now.to_zoned_datetime(zone).date());
        // The planner's own list, from its last finished pass. A day touched
        // since its last daily thinking isn't behind when nothing in it needs
        // doing again. Once passes stop, the touched days are all there is to go by.
        if let Ok(Some(inventory)) = solstone_core_system::work_inventory::read(&journal.0)
            && inventory.current_at(now.as_millisecond())
            && let Some(mut owed) = inventory.history.and_then(|history| history.owed_days)
        {
            owed.retain(|day| *day != today);
            return Json(json!(owed)).into_response();
        }
        let exclude = BTreeSet::from([today]);
        match updated_days(&journal.0, &exclude) {
            Ok(days) => Json(json!(days)).into_response(),
            Err(_) => talent_failure("Unable to load updated days"),
        }
    })
    .await
}

fn journal_config(journal: &Path) -> Result<Map<String, Value>, String> {
    read_journal_config(journal)
        .map_err(|error| error.to_string())
        .map(|read| read.config.unwrap_or_default())
}

fn talent_metadata(configs: Vec<TalentConfig>) -> BTreeMap<String, Value> {
    configs
        .into_iter()
        .map(|config| {
            let metadata = config.metadata;
            let key = config.key;
            let value = json!({
                "title": metadata
                    .get("title")
                    .cloned()
                    .unwrap_or_else(|| Value::String(key.clone())),
                "description": metadata.get("description").cloned().unwrap_or(Value::Null),
                "color": metadata
                    .get("color")
                    .cloned()
                    .unwrap_or_else(|| Value::String("#6c757d".to_owned())),
                "source": metadata
                    .get("source")
                    .cloned()
                    .unwrap_or_else(|| Value::String("system".to_owned())),
                "app": metadata.get("app").cloned().unwrap_or(Value::Null),
                "schedule": metadata.get("schedule").cloned().unwrap_or(Value::Null),
                "type": metadata.get("type").cloned().unwrap_or(Value::Null),
                "output_format": metadata.get("output").cloned().unwrap_or(Value::Null),
                "multi_facet": metadata.get("multi_facet").and_then(Value::as_bool).unwrap_or(false),
            });
            (key, value)
        })
        .collect()
}

fn facets(journal: &Path) -> BTreeMap<String, Value> {
    list_declared_facet_names(journal)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|name| {
            read_facet_declaration(journal, &name)
                .ok()
                .flatten()
                .map(|facet| {
                    let title = facet
                        .value()
                        .get("title")
                        .cloned()
                        .unwrap_or_else(|| Value::String(name.clone()));
                    (name, json!({"title": title, "color": facet.color}))
                })
        })
        .collect()
}

fn uses_for_day(journal: &Path, day: &str, facet_filter: Option<&str>) -> Vec<Value> {
    uses_for_day_with(journal, day, facet_filter, || {})
}

fn uses_for_day_with(
    journal: &Path,
    day: &str,
    facet_filter: Option<&str>,
    between_reads: impl FnOnce(),
) -> Vec<Value> {
    let talents = journal.join("talents");
    // A run leaves the active files before its row is in the index, so the files
    // are read first: a run that completes in between is in the index by then.
    let mut uses = active_uses(journal, &talents, day, facet_filter);
    between_reads();
    let indexed = read_day_index(&talents.join(format!("{day}.jsonl")), facet_filter);
    uses.retain(|run| !indexed.iter().any(|row| row["id"] == run["id"]));
    uses.extend(indexed);
    uses.sort_by_key(|value| {
        std::cmp::Reverse(
            value
                .get("start")
                .and_then(Value::as_i64)
                .unwrap_or_default(),
        )
    });
    uses
}

fn active_uses(
    journal: &Path,
    talents: &Path,
    day: &str,
    facet_filter: Option<&str>,
) -> Vec<Value> {
    let mut uses = Vec::new();
    let Ok(entries) = fs::read_dir(talents) else {
        return uses;
    };
    let mut active = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_dir()
                && path.file_name().and_then(|name| name.to_str()) != Some("facet_newsletter")
        })
        .collect::<Vec<_>>();
    active.sort();
    for directory in active {
        let Ok(files) = fs::read_dir(directory) else {
            continue;
        };
        for file in files.flatten().map(|entry| entry.path()) {
            let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !name.ends_with("_active.jsonl") || name.contains("_pending") || !file.is_file() {
                continue;
            }
            let Some((logical_day, use_info)) = active_use(&file, journal) else {
                continue;
            };
            if use_info.get("name").and_then(Value::as_str) == Some("facet_newsletter") {
                continue;
            }
            if logical_day == day
                && facet_filter.is_none_or(|facet| {
                    use_info.get("facet").and_then(Value::as_str) == Some(facet)
                })
            {
                uses.push(use_info);
            }
        }
    }
    uses
}

fn read_day_index(path: &Path, facet_filter: Option<&str>) -> Vec<Value> {
    if !path.is_file() {
        return Vec::new();
    }
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
        .filter(|entry| {
            entry.get("name").and_then(Value::as_str) != Some("facet_newsletter")
                && facet_filter
                    .is_none_or(|facet| entry.get("facet").and_then(Value::as_str) == Some(facet))
        })
        .filter_map(|entry| {
            let id = entry
                .get("use_id")
                .or_else(|| entry.get("agent_id"))?
                .clone();
            let status = entry.get("status").and_then(Value::as_str);
            Some(json!({
                "id": id,
                "name": entry.get("name").cloned().unwrap_or(Value::Null),
                "start": entry.get("ts").cloned().unwrap_or(Value::Null),
                "status": entry.get("status").cloned().unwrap_or(Value::Null),
                "prompt": entry.get("prompt").cloned().unwrap_or(Value::Null),
                "facet": entry.get("facet").cloned().unwrap_or(Value::Null),
                "failed": matches!(status, Some("error" | "unknown")),
                "runtime_seconds": entry.get("runtime_seconds").cloned().unwrap_or(Value::Null),
                "thinking_count": entry.get("thinking_count").cloned().unwrap_or(Value::Null),
                "tool_count": entry.get("tool_count").cloned().unwrap_or(Value::Null),
                "model": entry.get("model").cloned().unwrap_or(Value::Null),
                "provider": entry.get("provider").cloned().unwrap_or(Value::Null),
                "error_message": entry.get("error_message").cloned().unwrap_or(Value::Null),
                "reason_code": entry.get("reason_code").cloned().unwrap_or(Value::Null),
                "output_file": entry.get("output_file").cloned().unwrap_or(Value::Null),
            }))
        })
        .collect()
}

fn active_use(path: &Path, journal: &Path) -> Option<(String, Value)> {
    let text = fs::read_to_string(path).ok()?;
    let mut lines = text.lines();
    let id = path
        .file_stem()?
        .to_str()?
        .strip_suffix("_active")?
        .to_owned();
    let request = read_request(lines.next()?.trim(), path, &id).ok()?;
    let parsed = parse_events(lines);
    let output_file = output_file(&request, journal).ok().flatten();
    let zone = owner_zone(journal);
    let day = run_day(&request, &id, &zone);
    Some((
        day,
        json!({
            "id": id,
            "name": request.get("name").cloned().unwrap_or(Value::Null),
            "start": request_start(&request, &id),
            "status": "running",
            "prompt": request.get("prompt").cloned().unwrap_or_else(|| json!("")),
            "facet": request.get("facet").cloned().unwrap_or(Value::Null),
            "failed": false,
            "runtime_seconds": Value::Null,
            "thinking_count": parsed.thinking_count,
            "tool_count": parsed.tool_count,
            "model": parsed.model,
            "provider": request.get("provider").cloned().or(parsed.provider).unwrap_or(Value::Null),
            "error_message": Value::Null,
            "output_file": output_file,
        }),
    ))
}

const MAX_CACHED_JOURNALS: usize = 16;
const RACY_MTIME_WINDOW: Duration = Duration::from_secs(2);

struct OptString(Option<String>);

impl<'de> Deserialize<'de> for OptString {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct OptStringVisitor;

        impl<'de> Visitor<'de> for OptStringVisitor {
            type Value = OptString;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("any JSON value")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(OptString(Some(v.to_owned())))
            }

            fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(OptString(Some(v)))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(OptString(None))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(OptString(None))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(OptString(None))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(OptString(None))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(OptString(None))
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(OptString(None))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<de::IgnoredAny>()?.is_some() {}
                Ok(OptString(None))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map
                    .next_entry::<de::IgnoredAny, de::IgnoredAny>()?
                    .is_some()
                {}
                Ok(OptString(None))
            }
        }

        deserializer.deserialize_any(OptStringVisitor)
    }
}

enum CountField {
    Name,
    Facet,
    Other,
}

impl<'de> Deserialize<'de> for CountField {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CountFieldVisitor;

        impl<'de> Visitor<'de> for CountFieldVisitor {
            type Value = CountField;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object key")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(match v {
                    "name" => CountField::Name,
                    "facet" => CountField::Facet,
                    _ => CountField::Other,
                })
            }
        }

        deserializer.deserialize_str(CountFieldVisitor)
    }
}

#[derive(Default)]
struct CountRow {
    name: Option<String>,
    facet: Option<String>,
}

impl<'de> Deserialize<'de> for CountRow {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CountRowVisitor;

        impl<'de> Visitor<'de> for CountRowVisitor {
            type Value = CountRow;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("any JSON value")
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(CountRow::default())
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(CountRow::default())
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(CountRow::default())
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(CountRow::default())
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(CountRow::default())
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(CountRow::default())
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(CountRow::default())
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<de::IgnoredAny>()?.is_some() {}
                Ok(CountRow::default())
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut row = CountRow::default();
                while let Some(key) = map.next_key::<CountField>()? {
                    match key {
                        CountField::Name => row.name = map.next_value::<OptString>()?.0,
                        CountField::Facet => row.facet = map.next_value::<OptString>()?.0,
                        CountField::Other => {
                            let _ = map.next_value::<de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(row)
            }
        }

        deserializer.deserialize_any(CountRowVisitor)
    }
}

enum BadgeField {
    Name,
    Status,
    Id,
    Other,
}

impl<'de> Deserialize<'de> for BadgeField {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BadgeFieldVisitor;

        impl<'de> Visitor<'de> for BadgeFieldVisitor {
            type Value = BadgeField;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object key")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(match v {
                    "name" => BadgeField::Name,
                    "status" => BadgeField::Status,
                    "use_id" | "agent_id" => BadgeField::Id,
                    _ => BadgeField::Other,
                })
            }
        }

        deserializer.deserialize_str(BadgeFieldVisitor)
    }
}

#[derive(Default)]
struct BadgeRow {
    name: Option<String>,
    status: Option<String>,
    has_id: bool,
}

impl<'de> Deserialize<'de> for BadgeRow {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BadgeRowVisitor;

        impl<'de> Visitor<'de> for BadgeRowVisitor {
            type Value = BadgeRow;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("any JSON value")
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(BadgeRow::default())
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(BadgeRow::default())
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(BadgeRow::default())
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(BadgeRow::default())
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(BadgeRow::default())
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(BadgeRow::default())
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(BadgeRow::default())
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<de::IgnoredAny>()?.is_some() {}
                Ok(BadgeRow::default())
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut row = BadgeRow::default();
                while let Some(key) = map.next_key::<BadgeField>()? {
                    match key {
                        BadgeField::Name => row.name = map.next_value::<OptString>()?.0,
                        BadgeField::Status => row.status = map.next_value::<OptString>()?.0,
                        BadgeField::Id => {
                            let _ = map.next_value::<de::IgnoredAny>()?;
                            row.has_id = true;
                        }
                        BadgeField::Other => {
                            let _ = map.next_value::<de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(row)
            }
        }

        deserializer.deserialize_any(BadgeRowVisitor)
    }
}

fn count_day_file_text(text: &str) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for line in text.lines() {
        let Ok(row) = serde_json::from_str::<CountRow>(line.trim()) else {
            continue;
        };
        if row.name.as_deref() == Some("facet_newsletter") {
            continue;
        }
        let facet = row
            .facet
            .as_deref()
            .filter(|facet| !facet.is_empty())
            .unwrap_or("_none");
        *counts.entry(facet.to_owned()).or_default() += 1;
    }
    counts
}

fn failed_count_for_day_text(text: &str) -> usize {
    text.lines()
        .filter_map(|line| serde_json::from_str::<BadgeRow>(line.trim()).ok())
        .filter(|row| {
            row.name.as_deref() != Some("facet_newsletter")
                && row.has_id
                && matches!(row.status.as_deref(), Some("error" | "unknown"))
        })
        .count()
}

fn failed_count_for_day(journal: &Path, day: &str) -> usize {
    let path = journal.join("talents").join(format!("{day}.jsonl"));
    if !path.is_file() {
        return 0;
    }
    let Ok(text) = fs::read_to_string(&path) else {
        return 0;
    };
    failed_count_for_day_text(&text)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct FileStamp {
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    #[cfg(unix)]
    ctime_sec: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
    #[cfg(unix)]
    mtime_sec: i64,
    #[cfg(unix)]
    mtime_nsec: i64,
    #[cfg(not(unix))]
    modified: Option<SystemTime>,
    len: u64,
}

fn file_stamp(meta: &fs::Metadata) -> (FileStamp, Option<SystemTime>) {
    let modified = meta.modified().ok();
    #[cfg(unix)]
    let stamp = {
        use std::os::unix::fs::MetadataExt;
        FileStamp {
            dev: meta.dev(),
            ino: meta.ino(),
            ctime_sec: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
            mtime_sec: meta.mtime(),
            mtime_nsec: meta.mtime_nsec(),
            len: meta.len(),
        }
    };
    #[cfg(not(unix))]
    let stamp = FileStamp {
        modified,
        len: meta.len(),
    };
    (stamp, modified)
}

fn is_settled_mtime(modified: Option<SystemTime>, scan_started: SystemTime) -> bool {
    modified
        .and_then(|m| scan_started.duration_since(m).ok())
        .is_some_and(|age| age > RACY_MTIME_WINDOW)
}

#[derive(Clone)]
struct CachedDayFile {
    day: String,
    stamp: FileStamp,
    counts: BTreeMap<String, usize>,
}

struct JournalCountCache {
    generation: u64,
    last_used: u64,
    files: HashMap<PathBuf, CachedDayFile>,
}

#[derive(Default)]
struct TalentCountCache {
    tick: u64,
    journals: HashMap<PathBuf, JournalCountCache>,
}

fn talent_count_cache() -> &'static Mutex<TalentCountCache> {
    static CACHE: OnceLock<Mutex<TalentCountCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(TalentCountCache::default()))
}

fn normalize_journal_key(journal: &Path) -> PathBuf {
    fs::canonicalize(journal).unwrap_or_else(|_| journal.to_path_buf())
}

fn talent_use_counts(
    journal: &Path,
    month: Option<&str>,
) -> BTreeMap<String, BTreeMap<String, usize>> {
    talent_use_counts_inner(
        talent_count_cache(),
        journal,
        month,
        SystemTime::now(),
        None,
    )
    .0
}

fn talent_use_counts_inner(
    cache_mutex: &Mutex<TalentCountCache>,
    journal: &Path,
    month: Option<&str>,
    scan_started: SystemTime,
    before_commit: Option<&dyn Fn()>,
) -> (BTreeMap<String, BTreeMap<String, usize>>, usize) {
    let journal_key = normalize_journal_key(journal);
    let observed_gen = whole_journal_restore_generation(journal);

    let snapshot: HashMap<PathBuf, CachedDayFile> = {
        let mut cache = cache_mutex
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cache.tick = cache.tick.saturating_add(1);
        let tick = cache.tick;
        if let Some(entry) = cache.journals.get_mut(&journal_key) {
            entry.last_used = tick;
            if observed_gen > entry.generation {
                entry.files.clear();
                entry.generation = observed_gen;
                HashMap::new()
            } else if observed_gen < entry.generation {
                HashMap::new()
            } else {
                entry.files.clone()
            }
        } else {
            HashMap::new()
        }
    };

    let talents = journal_key.join("talents");
    let Ok(entries) = fs::read_dir(&talents) else {
        if let Some(hook) = before_commit {
            hook();
        }

        let current_gen = whole_journal_restore_generation(journal);
        if current_gen == observed_gen {
            let mut cache = cache_mutex
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(entry) = cache.journals.get_mut(&journal_key)
                && entry.generation == observed_gen
            {
                match month {
                    None => entry.files.clear(),
                    Some(prefix) => entry
                        .files
                        .retain(|_, cached| !cached.day.starts_with(prefix)),
                }
            }
        }
        return (BTreeMap::new(), 0);
    };

    let mut result: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    let mut updates: Vec<(PathBuf, CachedDayFile)> = Vec::new();
    let mut file_parses: usize = 0;

    for path in entries.flatten().map(|entry| entry.path()) {
        let Some(day) = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        if !is_day_key(&day) || month.is_some_and(|prefix| !day.starts_with(prefix)) {
            continue;
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let (pre_stamp, modified) = file_stamp(&meta);
        let settled = is_settled_mtime(modified, scan_started);
        if settled
            && let Some(cached) = snapshot.get(&path)
            && cached.stamp == pre_stamp
        {
            seen_paths.insert(path);
            if !cached.counts.is_empty() {
                let day_entry = result.entry(day).or_default();
                for (facet, count) in &cached.counts {
                    *day_entry.entry(facet.clone()).or_default() += count;
                }
            }
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        file_parses += 1;
        let counts = count_day_file_text(&text);
        if !counts.is_empty() {
            let day_entry = result.entry(day.clone()).or_default();
            for (facet, count) in &counts {
                *day_entry.entry(facet.clone()).or_default() += count;
            }
        }
        if settled {
            seen_paths.insert(path.clone());
            updates.push((
                path,
                CachedDayFile {
                    day,
                    stamp: pre_stamp,
                    counts,
                },
            ));
        }
    }

    if let Some(hook) = before_commit {
        hook();
    }

    let current_gen = whole_journal_restore_generation(journal);
    if current_gen == observed_gen {
        let mut cache = cache_mutex
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cache.tick = cache.tick.saturating_add(1);
        let tick = cache.tick;
        let can_commit = match cache.journals.get(&journal_key) {
            Some(entry) => entry.generation == observed_gen,
            None => true,
        };
        if can_commit {
            let entry = cache
                .journals
                .entry(journal_key.clone())
                .or_insert_with(|| JournalCountCache {
                    generation: observed_gen,
                    last_used: tick,
                    files: HashMap::new(),
                });
            entry.last_used = tick;
            entry.files.retain(|path, cached| {
                let in_scope = month.is_none_or(|prefix| cached.day.starts_with(prefix));
                if !in_scope {
                    return true;
                }
                seen_paths.contains(path)
            });
            for (path, cached) in updates {
                entry.files.insert(path, cached);
            }
            while cache.journals.len() > MAX_CACHED_JOURNALS {
                let victim = cache
                    .journals
                    .iter()
                    .filter(|(k, _)| *k != &journal_key)
                    .min_by_key(|(_, v)| v.last_used)
                    .map(|(k, _)| k.clone());
                match victim {
                    Some(key) => {
                        cache.journals.remove(&key);
                    }
                    None => break,
                }
            }
        }
    }

    (result, file_parses)
}

enum CandidateOutcome {
    Match,
    NonMatch,
    Unparseable,
}

fn read_run_candidate_use_id(path: &Path, use_id: &str) -> CandidateOutcome {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return CandidateOutcome::Unparseable,
    };
    let Some(line) = BufReader::new(file).lines().next() else {
        return CandidateOutcome::Unparseable;
    };
    let Ok(line) = line else {
        return CandidateOutcome::Unparseable;
    };
    let line = line.trim();
    if line.is_empty() {
        return CandidateOutcome::Unparseable;
    }
    let Ok(event) = serde_json::from_str::<Value>(line) else {
        return CandidateOutcome::Unparseable;
    };
    match event.get("use_id").and_then(Value::as_str) {
        Some(found) if found == use_id => CandidateOutcome::Match,
        Some(_) | None => CandidateOutcome::NonMatch,
    }
}

/// Find a run's log and whether it is still active. Completion renames an active
/// log, so a log missed by both scans is looked for once more under its final name.
fn find_run_file(talents: &Path, use_id: &str) -> Option<(PathBuf, bool)> {
    find_run_file_with(talents, use_id, || {})
}

fn find_run_file_with(
    talents: &Path,
    use_id: &str,
    mut between_scans: impl FnMut(),
) -> Option<(PathBuf, bool)> {
    let mut unparseable: Option<(PathBuf, bool)> = None;
    let scans = [
        (".jsonl", false),
        ("_active.jsonl", true),
        (".jsonl", false),
    ];
    for (scan, (suffix, active)) in scans.into_iter().enumerate() {
        if scan > 0 {
            between_scans();
        }
        let entries = fs::read_dir(talents).ok()?;
        for directory in entries.flatten().map(|entry| entry.path()).filter(|path| {
            path.is_dir()
                && path.file_name().and_then(|name| name.to_str()) != Some("facet_newsletter")
        }) {
            let path = directory.join(format!("{use_id}{suffix}"));
            if !path.is_file() {
                continue;
            }
            match read_run_candidate_use_id(&path, use_id) {
                CandidateOutcome::Match => return Some((path, active)),
                CandidateOutcome::NonMatch => {}
                CandidateOutcome::Unparseable => {
                    if unparseable.is_none() {
                        unparseable = Some((path, active));
                    }
                }
            }
        }
    }
    unparseable
}

enum RunError {
    Malformed,
    Operation(String),
}

fn read_request(first: &str, path: &Path, use_id: &str) -> Result<Value, RunError> {
    let directory = path.parent().ok_or(RunError::Malformed)?;
    if !matches!(
        parse_cortex_use_request(directory, use_id, first.as_bytes()),
        CortexUseCandidateRead::Accepted(_)
    ) {
        return Err(RunError::Malformed);
    }
    serde_json::from_str(first).map_err(|_| RunError::Malformed)
}

fn request_start(request: &Value, use_id: &str) -> i64 {
    request
        .get("ts")
        .and_then(Value::as_i64)
        .filter(|ts| *ts != 0)
        .unwrap_or_else(|| use_id.parse().unwrap_or_default())
}

fn read_run(path: &Path, journal: &Path, use_id: &str) -> Result<Value, RunError> {
    let text = fs::read_to_string(path).map_err(|error| RunError::Operation(error.to_string()))?;
    let mut lines = text.lines();
    let Some(first) = lines.next().map(str::trim).filter(|line| !line.is_empty()) else {
        return Err(RunError::Malformed);
    };
    let request = read_request(first, path, use_id)?;
    let parsed = parse_events(lines);
    let output_file = output_file(&request, journal).map_err(RunError::Operation)?;
    let start = request_start(&request, use_id);
    let end_state = parsed.end_state.as_deref().unwrap_or("unknown");
    let end = match end_state {
        "finish" => parsed.finish_ts,
        "error" => parsed.error_ts,
        _ => None,
    };
    let runtime_seconds = end
        .filter(|_| start > 0)
        .and_then(|end| end.checked_sub(start))
        .filter(|elapsed| *elapsed >= 0)
        .map(|elapsed| elapsed as f64 / 1000.0);
    let zone = owner_zone(journal);
    Ok(json!({
        "id": use_id,
        "name": request.get("name").cloned().unwrap_or(Value::Null),
        "start": start,
        "status": match end_state {
            "finish" => "completed",
            end_state => end_state,
        },
        "prompt": request.get("prompt").cloned().unwrap_or_else(|| json!("")),
        "facet": request.get("facet").cloned().unwrap_or(Value::Null),
        "failed": matches!(end_state, "error" | "unknown"),
        "runtime_seconds": runtime_seconds,
        "thinking_count": parsed.thinking_count,
        "tool_count": parsed.tool_count,
        "model": parsed.model,
        "provider": request.get("provider").cloned().or(parsed.provider).unwrap_or(Value::Null),
        "error_message": parsed.error_message,
        "reason_code": parsed.reason_code,
        "output_file": output_file,
        "events": parsed.events,
        "day": run_day(&request, use_id, &zone),
    }))
}

fn present_daily_error(run: &mut Value, journal: &Path, use_id: &str, locale: &str) -> Option<()> {
    let name = run.get("name")?.as_str()?;
    let identity = solstone_core_journal_io::DailyUnitIdentity::new(
        run.get("day")?.as_str()?,
        name,
        run.get("facet").and_then(Value::as_str).map(str::to_owned),
    );
    let event = run
        .get_mut("events")?
        .as_array_mut()?
        .iter_mut()
        .rev()
        .find(|event| {
            matches!(
                event.get("event").and_then(Value::as_str),
                Some("error" | "finish")
            )
        })?;
    if event.get("event")?.as_str()? != "error" {
        return None;
    }
    let record = solstone_core_journal_io::observe_daily_unit_record(journal, &identity).ok()??;
    let shown = solstone_core_journal_io::daily_error::recorded_stage_error(
        &record, use_id, event, locale,
    )?;
    event["error"] = Value::String(shown.clone());
    run["error_message"] = Value::String(shown.chars().take(200).collect());
    Some(())
}

/// The day a run belongs to: the one it was asked for, else the day it was started.
fn run_day(request: &Value, use_id: &str, zone: &solstone_core_journal_config::TimeZone) -> String {
    request
        .get("day")
        .and_then(Value::as_str)
        .filter(|day| !day.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| use_id_to_day(use_id, zone))
}

struct ParsedEvents {
    thinking_count: usize,
    tool_count: usize,
    model: Value,
    provider: Option<Value>,
    usage: Option<Value>,
    finish_ts: Option<i64>,
    error_ts: Option<i64>,
    error_message: Value,
    reason_code: Value,
    end_state: Option<String>,
    events: Vec<Value>,
}

fn parse_events<'a>(lines: impl Iterator<Item = &'a str>) -> ParsedEvents {
    let mut parsed = ParsedEvents {
        thinking_count: 0,
        tool_count: 0,
        model: Value::Null,
        provider: None,
        usage: None,
        finish_ts: None,
        error_ts: None,
        error_message: Value::Null,
        reason_code: Value::Null,
        end_state: None,
        events: Vec::new(),
    };
    for line in lines.map(str::trim).filter(|line| !line.is_empty()) {
        let Ok(mut event) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let kind = event
            .get("event")
            .and_then(Value::as_str)
            .map(str::to_owned);
        match kind.as_deref() {
            Some("thinking") => parsed.thinking_count += 1,
            Some("tool_start") => parsed.tool_count += 1,
            Some("start") => {
                parsed.model = event.get("model").cloned().unwrap_or(Value::Null);
                parsed.provider = event.get("provider").cloned();
            }
            Some("finish") => {
                parsed.finish_ts = event.get("ts").and_then(Value::as_i64);
                parsed.usage = event.get("usage").cloned();
                parsed.end_state = Some("finish".to_owned());
            }
            // An error the run went on after doesn't say how it ended.
            Some("error") if event.get("terminal") != Some(&Value::Bool(false)) => {
                parsed.error_ts = event.get("ts").and_then(Value::as_i64);
                parsed.reason_code = event.get("reason_code").cloned().unwrap_or(Value::Null);
                if let Some(message) = event
                    .get("error")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                {
                    parsed.error_message = json!(message.chars().take(200).collect::<String>());
                }
                parsed.end_state = Some("error".to_owned());
            }
            _ => {}
        }
        if let Some(object) = event.as_object_mut() {
            object.remove("raw");
        }
        parsed.events.push(event);
    }
    parsed
}

fn output_file(request: &Value, journal: &Path) -> Result<Option<String>, String> {
    let Some(output) = request.get("output").filter(|value| truthy(value)) else {
        return Ok(None);
    };
    let path = if let Some(path) = request
        .get("output_path")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())
    {
        PathBuf::from(path)
    } else {
        let Some(day) = request
            .get("day")
            .and_then(Value::as_str)
            .filter(|day| !day.is_empty())
        else {
            return Ok(None);
        };
        let name = request
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        get_output_path(
            &resolve_journal_path(journal, day).map_err(|error| error.to_string())?,
            name,
            request.get("segment").and_then(Value::as_str),
            output.as_str(),
            request.get("facet").and_then(Value::as_str),
            request
                .get("env")
                .and_then(Value::as_object)
                .and_then(|env| env.get("SOL_STREAM"))
                .and_then(Value::as_str),
        )
    };
    if !path.exists() {
        return Ok(None);
    }
    // Keep the named in-journal path; the fetch route resolves symlinks and
    // enforces containment before reading any bytes.
    path.strip_prefix(journal)
        .or_else(|error| match journal.canonicalize() {
            // Stored explicit outputs may already carry Windows' canonical
            // verbatim prefix, while the caller retains its original root.
            Ok(canonical) => path.strip_prefix(canonical),
            Err(_) => Err(error),
        })
        .map(|path| {
            // This value is a logical fetch coordinate, not a native path.
            path.iter()
                .map(|part| part.to_str())
                .collect::<Option<Vec<_>>>()
                .map(|parts| parts.join("/"))
        })
        .map_err(|error| error.to_string())
}

fn use_id_to_day(use_id: &str, zone: &solstone_core_journal_config::TimeZone) -> String {
    use_id
        .parse::<i64>()
        .ok()
        .and_then(|millis| jiff::Timestamp::from_millisecond(millis).ok())
        .map(|timestamp| solstone_core_time::day_key(zone.to_datetime(timestamp).date()))
        .unwrap_or_default()
}

fn month_key(value: &str) -> bool {
    value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_digit())
}
fn string_value<'a>(map: &'a Map<String, Value>, key: &str) -> &'a str {
    map.get(key).and_then(Value::as_str).unwrap_or_default()
}
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_i64() != Some(0) && value.as_u64() != Some(0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

fn error(reason: &str, message: &str, detail: impl Into<String>, status: StatusCode) -> Response {
    error_envelope(reason, message, detail, status).into_response()
}
fn talent_failure(detail: impl Into<String>) -> Response {
    error(
        "talent_operation_failed",
        "run information couldn't be loaded.",
        detail,
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}
fn invalid_path() -> Response {
    // Sol deliberately treats a rejected output path as a containment refusal
    // (403), overriding INVALID_PATH's generic 400 status from reasons.py.
    error(
        "invalid_path",
        "that path couldn't be used.",
        "Invalid path",
        StatusCode::FORBIDDEN,
    )
}
fn file_not_found() -> Response {
    error(
        "file_not_found",
        "that file isn't available.",
        "File not found",
        StatusCode::NOT_FOUND,
    )
}
fn file_read_failed(detail: impl Into<String>) -> Response {
    error(
        "file_read_failed",
        "that file couldn't be read.",
        detail,
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}

fn is_facet_news_path(path: &Path) -> bool {
    let mut components = path.components();
    matches!(
        (
            components.next(),
            components.next(),
            components.next(),
            components.next(),
            components.next(),
        ),
        (
            Some(std::path::Component::Normal(c0)),
            Some(std::path::Component::Normal(_facet)),
            Some(std::path::Component::Normal(c2)),
            Some(std::path::Component::Normal(_file)),
            None,
        ) if c0 == "facets" && c2 == "news"
    )
}

fn is_under_facet_newsletter(path: &Path) -> bool {
    let mut iter = path.components().filter_map(|c| match c {
        std::path::Component::Normal(p) => p.to_str(),
        _ => None,
    });
    matches!(
        (iter.next(), iter.next()),
        (Some("talents"), Some("facet_newsletter"))
    )
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use axum::routing::get;
    use filetime::FileTime;
    use tower::ServiceExt;

    use super::*;

    #[test]
    fn saved_output_coordinates_can_be_fetched() {
        let root = tempfile::tempdir().expect("journal");
        let day = root.path().join("chronicle").join("20260101");
        let output = day.join("talents").join("demo.md");
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, "saved output").unwrap();
        for request in [
            json!({"output": "md", "output_path": output}),
            json!({"output": "md", "output_path": output.canonicalize().unwrap()}),
            json!({"output": "md", "day": "20260101", "name": "demo"}),
        ] {
            let coordinate = output_file(&request, root.path()).unwrap().unwrap();
            assert_eq!(coordinate, "chronicle/20260101/talents/demo.md");
            assert_eq!(
                resolve_journal_path(root.path(), &coordinate).unwrap(),
                output
            );
        }
    }

    #[tokio::test]
    async fn preview_composes_distinct_sections_without_journal_write() {
        let root = tempfile::TempDir::new().expect("journal root");
        fs::create_dir_all(root.path().join("talent")).expect("talent root");
        fs::create_dir_all(root.path().join("apps")).expect("apps root");
        fs::create_dir_all(root.path().join("think/templates")).expect("template root");
        fs::create_dir_all(root.path().join("config")).expect("config root");
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1},"agent":{"name":"Agent"},"identity":{"name":"Owner"}}"#,
        )
        .expect("config");
        fs::write(
            root.path().join("talent/demo.md"),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024,\n\"title\": \"\",\n\"output\": \"json\",\n\"system_instruction\": \"SYSTEM\",\n\"extra_context\": \"CONTEXT\"\n}\nINSTRUCTIONS\n",
        )
        .expect("talent");
        let config = root.path().join("config/journal.json");
        let before = fs::read(&config).expect("config bytes");
        let authored = FileTime::from_unix_time(1_700_000_000, 0);
        filetime::set_file_mtime(&config, authored).expect("mtime stamps");
        let roots = TalentRoots::explicit(
            root.path().join("talent"),
            root.path().join("apps"),
            root.path().join("think/templates"),
        );
        let app = axum::Router::new()
            .route("/preview/{*name}", get(api_preview_prompt))
            .layer(Extension(Arc::new(roots)))
            .layer(Extension(Arc::new(JournalRoot(root.path().to_path_buf()))));
        let response = app
            .oneshot(
                Request::get("/preview/demo")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("json");
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["title"], "");
        assert_eq!(
            body["full_prompt"],
            "## System Instruction\n\nSYSTEM\n\n## Context\n\nCONTEXT\n\n## Instructions\n\nINSTRUCTIONS"
        );
        assert_eq!(fs::read(&config).expect("config bytes"), before);
        assert_eq!(
            FileTime::from_last_modification_time(&fs::metadata(&config).expect("metadata")),
            authored
        );
    }

    #[test]
    fn talent_metadata_preserves_explicit_empty_values() {
        let config = TalentConfig {
            key: "empty".to_owned(),
            file: "talent/empty.md".to_owned(),
            metadata: Map::from_iter([
                ("title".to_owned(), json!("")),
                ("description".to_owned(), json!("")),
                ("color".to_owned(), json!("")),
                ("source".to_owned(), json!("")),
            ]),
            body: String::new(),
        };
        let metadata = talent_metadata(vec![config]);
        let empty = &metadata["empty"];
        assert_eq!(empty["title"], "");
        assert_eq!(empty["description"], "");
        assert_eq!(empty["color"], "");
        assert_eq!(empty["source"], "");
    }

    #[test]
    fn share_layout_resolves_and_fails_when_anchor_removed() {
        let root = tempfile::TempDir::new().expect("share layout root");
        let bin = root.path().join("bin");
        let share = root.path().join("share");
        fs::create_dir_all(&bin).unwrap();
        for relative in [
            solstone_core_journal::LAYOUT_BUNDLE_ANCHOR,
            solstone_core_journal::LAYOUT_LAYOUT_ANCHOR,
            solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR,
        ] {
            let path = share.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, relative).unwrap();
        }
        let roots = TalentRoots::from_executable_dir(&bin).unwrap();
        assert_eq!(roots.talent_root, share.join("solstone/talent"));
        assert_eq!(roots.apps_root, share.join("solstone/apps"));
        fs::remove_file(share.join(solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR)).unwrap();
        assert!(TalentRoots::from_executable_dir(&bin).is_err());
    }

    #[test]
    fn read_run_candidate_use_id_classifies_match_mismatch_missing_and_unparseable() {
        let root = tempfile::TempDir::new().expect("root");
        let path = root.path().join("run.jsonl");
        fs::write(&path, r#"{"event":"request","use_id":"hit"}"#).expect("match");
        assert!(matches!(
            read_run_candidate_use_id(&path, "hit"),
            CandidateOutcome::Match
        ));
        fs::write(&path, r#"{"event":"request","use_id":"other"}"#).expect("mismatch");
        assert!(matches!(
            read_run_candidate_use_id(&path, "hit"),
            CandidateOutcome::NonMatch
        ));
        fs::write(&path, r#"{"event":"request"}"#).expect("missing");
        assert!(matches!(
            read_run_candidate_use_id(&path, "hit"),
            CandidateOutcome::NonMatch
        ));
        fs::write(&path, "").expect("empty");
        assert!(matches!(
            read_run_candidate_use_id(&path, "hit"),
            CandidateOutcome::Unparseable
        ));
        fs::write(&path, "not-json\n").expect("invalid");
        assert!(matches!(
            read_run_candidate_use_id(&path, "hit"),
            CandidateOutcome::Unparseable
        ));
        fs::write(&path, [0xff, 0xfe]).expect("non-utf8");
        assert!(matches!(
            read_run_candidate_use_id(&path, "hit"),
            CandidateOutcome::Unparseable
        ));
        fs::remove_file(&path).expect("vanish");
        assert!(matches!(
            read_run_candidate_use_id(&path, "hit"),
            CandidateOutcome::Unparseable
        ));
    }

    #[test]
    fn a_run_started_without_a_day_reads_the_day_it_started() {
        let root = tempfile::TempDir::new().expect("root");
        let directory = root.path().join("talents/demo");
        fs::create_dir_all(&directory).expect("talent directory");
        let use_id = "1767268800000";
        let path = directory.join(format!("{use_id}.jsonl"));
        fs::write(
            &path,
            format!(r#"{{"event":"request","use_id":"{use_id}","name":"demo"}}"#),
        )
        .expect("run");
        let Ok(run) = read_run(&path, root.path(), use_id) else {
            panic!("run detail");
        };
        let day = run["day"].as_str().expect("day");
        assert!(is_day_key(day), "{run}");
        let zone = owner_zone(root.path());
        assert_eq!(day, use_id_to_day(use_id, &zone));

        fs::write(
            &path,
            format!(r#"{{"event":"request","use_id":"{use_id}","name":"demo","day":"20250101"}}"#),
        )
        .expect("run with day");
        let Ok(run) = read_run(&path, root.path(), use_id) else {
            panic!("run detail");
        };
        assert_eq!(run["day"], "20250101");
    }

    #[test]
    fn a_run_that_completes_while_the_day_is_read_is_listed_once() {
        let root = tempfile::TempDir::new().expect("root");
        let talents = root.path().join("talents");
        fs::create_dir_all(talents.join("demo")).expect("talent directory");
        let request = |id: &str| {
            format!(
                r#"{{"event":"request","use_id":"{id}","name":"demo","day":"20260903","ts":{id}}}"#
            )
        };
        let active = talents.join("demo/2000_active.jsonl");
        let index = talents.join("20260903.jsonl");
        fs::write(&active, request("2000")).expect("a run under way");
        fs::write(talents.join("demo/3000_active.jsonl"), request("3000")).expect("another");
        let row = |id: u32| {
            format!(r#"{{"use_id":"{id}","name":"demo","status":"completed","ts":{id}}}"#) + "\n"
        };
        fs::write(&index, row(1000)).expect("day index");

        let uses = uses_for_day_with(root.path(), "20260903", None, || {
            fs::rename(&active, talents.join("demo/2000.jsonl")).expect("the run completes");
            fs::write(&index, row(1000) + &row(2000)).expect("and is indexed");
        });
        let listed = uses
            .iter()
            .map(|run| (run["id"].as_str().unwrap(), run["status"].as_str().unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(
            listed,
            [
                ("3000", "running"),
                ("2000", "completed"),
                ("1000", "completed")
            ]
        );
    }

    #[test]
    fn a_run_that_completes_between_the_scans_is_found() {
        let root = tempfile::TempDir::new().expect("root");
        let talents = root.path().join("talents");
        fs::create_dir_all(talents.join("demo")).expect("talent directory");
        let active = talents.join("demo/run-m_active.jsonl");
        let completed = talents.join("demo/run-m.jsonl");
        fs::write(&active, r#"{"event":"request","use_id":"run-m"}"#).expect("active run");
        let found = find_run_file_with(&talents, "run-m", || {
            if active.is_file() {
                fs::rename(&active, &completed).expect("the run completes");
            }
        });
        assert_eq!(found, Some((completed, false)));
    }

    #[test]
    fn a_run_reports_how_it_ended() {
        let root = tempfile::TempDir::new().expect("root");
        let directory = root.path().join("talents/demo");
        fs::create_dir_all(&directory).expect("talent directory");
        let path = directory.join("1000.jsonl");
        let passing = json!({"event":"error","error":"slow","reason_code":"provider_unavailable","terminal":false,"ts":1500});
        let failure = |terminal: Value| {
            let mut event = json!({"event":"error","error":"refused","reason_code":"provider_key_invalid","ts":2000});
            if !terminal.is_null() {
                event["terminal"] = terminal;
            }
            event
        };
        let finish = json!({"event":"finish","result":"Written","ts":3000});
        for (events, status, failed, reason) in [
            (vec![finish.clone()], "completed", false, Value::Null),
            (
                vec![failure(Value::Null)],
                "error",
                true,
                json!("provider_key_invalid"),
            ),
            (
                vec![failure(json!(true))],
                "error",
                true,
                json!("provider_key_invalid"),
            ),
            (
                vec![finish.clone(), passing.clone()],
                "completed",
                false,
                Value::Null,
            ),
            (vec![passing.clone()], "unknown", true, Value::Null),
            (vec![], "unknown", true, Value::Null),
        ] {
            let mut lines = vec![
                json!({"event":"request","use_id":"1000","name":"demo","ts":1000}).to_string(),
            ];
            lines.extend(events.iter().map(Value::to_string));
            fs::write(&path, lines.join("\n")).expect("run log");
            let run = read_run(&path, root.path(), "1000").unwrap_or_else(|_| panic!("{lines:?}"));
            assert_eq!(run["status"], status, "{lines:?}");
            assert_eq!(run["failed"], failed, "{lines:?}");
            assert_eq!(run["reason_code"], reason, "{lines:?}");
            assert_eq!(run["events"], json!(events), "{lines:?}");
        }
    }

    #[test]
    fn run_duration_uses_only_valid_timestamps_for_the_final_terminal_state() {
        let root = tempfile::TempDir::new().expect("root");
        let directory = root.path().join("talents/demo");
        fs::create_dir_all(&directory).expect("talent directory");
        let cases = [
            (
                json!({}),
                "1792376400786",
                vec![json!({"event":"finish","result":"Written"})],
                Value::Null,
                false,
            ),
            (
                json!({}),
                "1000",
                vec![json!({"event":"error","error":"refused"})],
                Value::Null,
                true,
            ),
            (
                json!({"ts":1000}),
                "1000",
                vec![json!({"event":"finish","ts":"2000"})],
                Value::Null,
                false,
            ),
            (
                json!({"ts":1000}),
                "1000",
                vec![json!({"event":"error","ts":2000.5})],
                Value::Null,
                true,
            ),
            (
                json!({}),
                "1000",
                vec![json!({"event":"finish","ts":2500})],
                json!(1.5),
                false,
            ),
            (
                json!({"ts":1000}),
                "9999",
                vec![json!({"event":"error","ts":1000})],
                json!(0.0),
                true,
            ),
            (
                json!({"ts":2000}),
                "1000",
                vec![json!({"event":"finish","ts":1000})],
                Value::Null,
                false,
            ),
            (
                json!({"ts":-1}),
                "1000",
                vec![json!({"event":"finish","ts":1000})],
                Value::Null,
                false,
            ),
            (
                json!({}),
                "unknown",
                vec![json!({"event":"finish","ts":1000})],
                Value::Null,
                false,
            ),
            (
                json!({"ts":1}),
                "1000",
                vec![json!({"event":"error","ts":i64::MIN})],
                Value::Null,
                true,
            ),
            (
                json!({"ts":1000}),
                "1000",
                vec![
                    json!({"event":"error","ts":2000}),
                    json!({"event":"finish"}),
                ],
                Value::Null,
                false,
            ),
            (
                json!({"ts":1000}),
                "1000",
                vec![
                    json!({"event":"finish","ts":2000}),
                    json!({"event":"error"}),
                ],
                Value::Null,
                true,
            ),
            (
                json!({"ts":1000}),
                "1000",
                vec![
                    json!({"event":"finish","ts":2000}),
                    json!({"event":"finish"}),
                ],
                Value::Null,
                false,
            ),
        ];
        for (mut request, use_id, events, duration, failed) in cases {
            let path = directory.join(format!("{use_id}.jsonl"));
            request["event"] = json!("request");
            request["use_id"] = json!(use_id);
            request["name"] = json!("demo");
            let mut lines = vec![request.to_string()];
            lines.extend(events.iter().map(Value::to_string));
            fs::write(&path, lines.join("\n")).expect("run log");
            let run = read_run(&path, root.path(), use_id)
                .unwrap_or_else(|_| panic!("run detail: {lines:?}"));
            assert_eq!(run["runtime_seconds"], duration, "{lines:?}");
            assert_eq!(run["failed"], failed, "{lines:?}");
            assert_eq!(run["events"], json!(events), "{lines:?}");
            if request.get("ts").is_none() && use_id == "1000" {
                assert_eq!(run["start"], 1000);
            }
        }
    }

    #[test]
    fn newsletter_runs_and_index_rows_are_hidden_from_uses_for_day_and_find_run_file() {
        let root = tempfile::tempdir().expect("journal");
        let talents = root.path().join("talents");
        fs::create_dir_all(talents.join("facet_newsletter")).expect("newsletter dir");
        fs::create_dir_all(talents.join("morning_briefing")).expect("briefing dir");

        let day_index = talents.join("20260101.jsonl");
        let nl_row = json!({
            "use_id": "nl-completed-1",
            "name": "facet_newsletter",
            "facet": "work",
            "status": "completed",
            "ts": 1000
        });
        let mb_row = json!({
            "use_id": "mb-completed-1",
            "name": "morning_briefing",
            "facet": "personal",
            "status": "completed",
            "ts": 2000
        });
        fs::write(&day_index, format!("{nl_row}\n{mb_row}\n")).expect("day index");

        let nl_active = talents.join("facet_newsletter/nl-active-1_active.jsonl");
        fs::write(
            &nl_active,
            r#"{"event":"request","use_id":"nl-active-1","name":"facet_newsletter","day":"20260101","ts":1100}"#,
        )
        .expect("newsletter active");

        let mb_active = talents.join("morning_briefing/mb-active-1_active.jsonl");
        fs::write(
            &mb_active,
            r#"{"event":"request","use_id":"mb-active-1","name":"morning_briefing","day":"20260101","ts":2100}"#,
        )
        .expect("briefing active");

        let nl_run = talents.join("facet_newsletter/nl-completed-1.jsonl");
        fs::write(
            &nl_run,
            r#"{"event":"request","use_id":"nl-completed-1","name":"facet_newsletter","day":"20260101","ts":1000}"#,
        )
        .expect("newsletter run");

        let mb_run = talents.join("morning_briefing/mb-completed-1.jsonl");
        fs::write(
            &mb_run,
            r#"{"event":"request","use_id":"mb-completed-1","name":"morning_briefing","day":"20260101","ts":2000}"#,
        )
        .expect("briefing run");

        let uses = uses_for_day(root.path(), "20260101", None);
        assert_eq!(uses.len(), 2);
        for u in &uses {
            assert_ne!(
                u.get("name").and_then(Value::as_str),
                Some("facet_newsletter")
            );
            assert_eq!(
                u.get("name").and_then(Value::as_str),
                Some("morning_briefing")
            );
        }
        let ids: Vec<_> = uses
            .iter()
            .map(|u| u.get("id").and_then(Value::as_str).unwrap())
            .collect();
        assert!(ids.contains(&"mb-completed-1"));
        assert!(ids.contains(&"mb-active-1"));

        assert!(nl_active.is_file());
        assert!(nl_run.is_file());
        assert!(mb_active.is_file());
        assert!(mb_run.is_file());
        assert!(day_index.is_file());

        assert_eq!(find_run_file(&talents, "nl-completed-1"), None);
        assert_eq!(find_run_file(&talents, "nl-active-1"), None);
        assert_eq!(
            find_run_file(&talents, "mb-completed-1"),
            Some((mb_run, false))
        );
        assert_eq!(
            find_run_file(&talents, "mb-active-1"),
            Some((mb_active, true))
        );

        let day_index_bytes = fs::read(&day_index).expect("day index bytes");
        let counts = talent_use_counts(root.path(), None);
        let day_counts = counts.get("20260101").unwrap();
        assert_eq!(day_counts.get("work"), None);
        assert_eq!(day_counts.get("personal"), Some(&1));
        assert_eq!(
            fs::read(&day_index).expect("day index unchanged"),
            day_index_bytes
        );
    }

    #[test]
    fn newsletter_only_day_contributes_no_counts_and_bytes_unchanged() {
        let root = tempfile::tempdir().expect("journal");
        let talents = root.path().join("talents");
        fs::create_dir_all(&talents).expect("talents dir");

        let day_index = talents.join("20260101.jsonl");
        let nl_row = json!({
            "use_id": "nl-completed-1",
            "name": "facet_newsletter",
            "facet": "work",
            "status": "completed",
            "ts": 1000
        });
        let content = format!("{nl_row}\n");
        let bytes = content.as_bytes().to_vec();
        fs::write(&day_index, &content).expect("day index");

        let counts = talent_use_counts(root.path(), None);
        assert!(!counts.contains_key("20260101"));
        assert_eq!(fs::read(&day_index).expect("day index unchanged"), bytes);
    }

    #[tokio::test]
    async fn api_output_file_refuses() {
        let root = tempfile::tempdir().expect("journal");

        let news_file = root.path().join("facets/work/news/20260101.md");
        fs::create_dir_all(news_file.parent().unwrap()).expect("news dir");
        let news_sentinel = "SENTINEL_NEWSLETTER_OUTPUT_NEVER_SERVED_12345";
        fs::write(&news_file, news_sentinel).expect("write news file");

        let nl_file = root.path().join("talents/facet_newsletter/nl-1.jsonl");
        fs::create_dir_all(nl_file.parent().unwrap()).expect("nl dir");
        let sentinel = "SENTINEL_NEWSLETTER_RUN_OUTPUT";
        let nl_bytes =
            format!("{{\"type\": \"finish\", \"output\": \"{sentinel}\"}}\n").into_bytes();
        fs::write(&nl_file, &nl_bytes).expect("write newsletter run file");

        let mb_file = root.path().join("talents/morning_briefing/mb-1.jsonl");
        fs::create_dir_all(mb_file.parent().unwrap()).expect("mb dir");
        let surviving = "SURVIVING_BRIEFING_OUTPUT";
        fs::write(&mb_file, surviving).expect("write morning briefing run file");

        let chronicle_file = root
            .path()
            .join("chronicle/20260101/talents/morning_briefing.md");
        fs::create_dir_all(chronicle_file.parent().unwrap()).expect("chronicle dir");
        let chronicle_body = "# Morning Briefing\n\nAll clear.";
        fs::write(&chronicle_file, chronicle_body).expect("write chronicle file");

        let app = axum::Router::new()
            .route("/output/{day}/{*path}", axum::routing::get(api_output_file))
            .layer(Extension(Arc::new(JournalRoot(root.path().to_path_buf()))));

        // Refuse facets/<facet>/news/<file>
        let response = app
            .clone()
            .oneshot(
                Request::get("/output/20260101/facets/work/news/20260101.md")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let body_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("bytes");
        let body_str = String::from_utf8_lossy(&body_bytes);
        assert!(!body_str.contains(news_sentinel));
        let error_val: Value = serde_json::from_str(&body_str).expect("json error");
        assert_eq!(error_val["reason_code"], "file_not_found");
        assert_eq!(error_val["error"], "that file isn't available.");

        // Refuse supplied path talents/facet_newsletter/nl-1.jsonl
        let response = app
            .clone()
            .oneshot(
                Request::get("/output/20260101/talents/facet_newsletter/nl-1.jsonl")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let body_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("bytes");
        let body_str = String::from_utf8_lossy(&body_bytes);
        assert!(!body_str.contains(sentinel));
        let error_val: Value = serde_json::from_str(&body_str).expect("json error");
        assert_eq!(error_val["reason_code"], "file_not_found");
        assert_eq!(error_val["error"], "that file isn't available.");

        // Refuse resolved alias talents/./facet_newsletter/nl-1.jsonl
        let response = app
            .clone()
            .oneshot(
                Request::get("/output/20260101/talents/./facet_newsletter/nl-1.jsonl")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let body_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("bytes");
        let body_str = String::from_utf8_lossy(&body_bytes);
        assert!(!body_str.contains(sentinel));
        let error_val: Value = serde_json::from_str(&body_str).expect("json error");
        assert_eq!(error_val["reason_code"], "file_not_found");
        assert_eq!(error_val["error"], "that file isn't available.");

        // On Unix, symlink chronicle/20260101/talents/alias.jsonl to that run file and refuse request path 20260101/talents/alias.jsonl
        #[cfg(unix)]
        {
            let link_file = root.path().join("chronicle/20260101/talents/alias.jsonl");
            fs::create_dir_all(link_file.parent().unwrap()).expect("alias parent dir");
            std::os::unix::fs::symlink(&nl_file, &link_file).expect("symlink run file");
            let response = app
                .clone()
                .oneshot(
                    Request::get("/output/20260101/20260101/talents/alias.jsonl")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
            let body_bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("bytes");
            let body_str = String::from_utf8_lossy(&body_bytes);
            assert!(!body_str.contains(sentinel));
            let error_val: Value = serde_json::from_str(&body_str).expect("json error");
            assert_eq!(error_val["reason_code"], "file_not_found");
            assert_eq!(error_val["error"], "that file isn't available.");
        }

        // After all refusals, the run file bytes are unchanged
        assert_eq!(fs::read(&nl_file).expect("read nl file"), nl_bytes);

        // Positive control: talents/morning_briefing/mb-1.jsonl returns 200 and surviving text
        let response = app
            .clone()
            .oneshot(
                Request::get("/output/20260101/talents/morning_briefing/mb-1.jsonl")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let body_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("bytes");
        let body_val: Value = serde_json::from_slice(&body_bytes).expect("json response");
        assert_eq!(body_val["content"], surviving);

        // Existing chronicle morning_briefing.md control stays
        let response = app
            .oneshot(
                Request::get("/output/20260101/chronicle/20260101/talents/morning_briefing.md")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let body_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("bytes");
        let body_val: Value = serde_json::from_slice(&body_bytes).expect("json response");
        assert_eq!(body_val["content"], chronicle_body);
        assert_eq!(body_val["format"], "md");
    }

    fn reference_count_day_file_text(text: &str) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for entry in text
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
        {
            if entry.get("name").and_then(Value::as_str) == Some("facet_newsletter") {
                continue;
            }
            let facet = entry
                .get("facet")
                .and_then(Value::as_str)
                .filter(|facet| !facet.is_empty())
                .unwrap_or("_none");
            *counts.entry(facet.to_owned()).or_default() += 1;
        }
        counts
    }

    fn reference_failed_count_for_day_text(text: &str) -> usize {
        text.lines()
            .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
            .filter(|entry| {
                entry.get("name").and_then(Value::as_str) != Some("facet_newsletter")
                    && (entry.get("use_id").is_some() || entry.get("agent_id").is_some())
                    && matches!(
                        entry.get("status").and_then(Value::as_str),
                        Some("error" | "unknown")
                    )
            })
            .count()
    }

    fn talent_use_counts_with_stats(
        cache: &Mutex<TalentCountCache>,
        journal: &Path,
        month: Option<&str>,
        now: SystemTime,
    ) -> (BTreeMap<String, BTreeMap<String, usize>>, usize) {
        talent_use_counts_inner(cache, journal, month, now, None)
    }

    fn cached_file_paths(cache: &Mutex<TalentCountCache>, journal: &Path) -> HashSet<PathBuf> {
        let key = normalize_journal_key(journal);
        cache
            .lock()
            .expect("cache lock")
            .journals
            .get(&key)
            .map(|entry| entry.files.keys().cloned().collect())
            .unwrap_or_default()
    }

    fn write_aged(path: &Path, bytes: &[u8], age_secs: u64, now: SystemTime) {
        fs::write(path, bytes).expect("write aged file");
        let target = now - Duration::from_secs(age_secs);
        filetime::set_file_mtime(path, FileTime::from_system_time(target)).expect("set mtime");
    }

    #[test]
    fn streaming_parsers_match_value_reference_across_edge_cases() {
        let lines = [
            // Normal rows and facet_newsletter
            r#"{"use_id":"u1","name":"brief","facet":"work","status":"completed","extra":{"deep":[1,2,{"a":"b"}]}}"#,
            r#"{"use_id":"u2","name":"facet_newsletter","facet":"work","status":"error"}"#,
            r#"{"use_id":"u3","name":"brief","facet":"","status":"error"}"#,
            r#"{"use_id":"u4","name":"brief","status":"unknown"}"#,
            r#"{"use_id":"u5","name":123,"facet":456,"status":"error"}"#,
            // Escaped keys and escaped values
            r#"{"\u0066acet":"work","use_id":"u6","status":"error"}"#,
            r#"{"a\"b":1,"facet":"work","agent_id":"a1","status":"unknown"}"#,
            r#"{"facet":"a\"b\u0021","use_id":"u7","status":"error"}"#,
            r#"{"\u006eame":"facet_newsletter","facet":"work","use_id":"u8","status":"error"}"#,
            // Duplicate keys: last-key-wins including scalar and nested containers
            r#"{"facet":"work","facet":123,"use_id":"u9","status":"completed"}"#,
            r#"{"facet":"work","facet":{"a":1},"use_id":"u10","status":"completed"}"#,
            r#"{"facet":"work","facet":["x"],"use_id":"u11","status":"completed"}"#,
            r#"{"status":"error","status":null,"use_id":"u12","facet":"home"}"#,
            r#"{"status":"error","status":["x"],"use_id":"u13","facet":"home"}"#,
            r#"{"status":"completed","status":"error","use_id":"u14","facet":"home"}"#,
            r#"{"name":"facet_newsletter","name":"ok","facet":"recovered","use_id":"u15","status":"error"}"#,
            r#"{"name":"ok","name":"facet_newsletter","facet":"hidden","use_id":"u16","status":"error"}"#,
            r#"{"name":"facet_newsletter","name":123,"facet":"num_name","use_id":"u17","status":"error"}"#,
            // ID key presence nuances
            r#"{"use_id":null,"name":"brief","status":"error","facet":"null_uid"}"#,
            r#"{"agent_id":"a2","name":"brief","status":"error","facet":"agent_only"}"#,
            r#"{"agent_id":null,"name":"brief","status":"unknown","facet":"null_aid"}"#,
            r#"{"name":"brief","status":"error","facet":"no_id"}"#,
            // Non-object JSON values
            "123",
            "null",
            "[1, 2, 3]",
            r#""just a string""#,
            "true",
            // Malformed JSON lines and malformed nested values
            "{bad json",
            r#"{"facet":"work","extra":[1,]}"#,
            r#"{"facet":"work"} trailing"#,
            "",
            "   ",
        ];

        // Join with CRLF and omit final newline to exercise both CRLF and trailing line.
        let crlf_no_trailing = lines.join("\r\n");
        let lf_with_trailing = format!("{}\n", lines.join("\n"));

        for text in [&crlf_no_trailing, &lf_with_trailing] {
            assert_eq!(
                count_day_file_text(text),
                reference_count_day_file_text(text),
                "count_day_file_text parity mismatch"
            );
            assert_eq!(
                failed_count_for_day_text(text),
                reference_failed_count_for_day_text(text),
                "failed_count_for_day_text parity mismatch"
            );
        }

        // Verify positive expected counts so both sides are non-trivial.
        let counts = count_day_file_text(&crlf_no_trailing);
        assert_eq!(counts.get("work"), Some(&3));
        assert_eq!(counts.get("a\"b!"), Some(&1));
        assert_eq!(counts.get("recovered"), Some(&1));
        assert_eq!(counts.get("hidden"), None);
        assert_eq!(counts.get("num_name"), Some(&1));
        assert!(counts.get("_none").copied().unwrap_or(0) >= 10);
        assert_eq!(failed_count_for_day_text(&crlf_no_trailing), 12);

        // Invalid UTF-8 mid-file causes whole-file skip for both counts and badge.
        let root = tempfile::tempdir().expect("journal");
        let talents = root.path().join("talents");
        fs::create_dir_all(&talents).expect("talents");
        let bad_utf8 = talents.join("20260901.jsonl");
        let mut bytes =
            br#"{"use_id":"u1","name":"brief","facet":"work","status":"error"}"#.to_vec();
        bytes.extend_from_slice(b"\n");
        bytes.extend_from_slice(&[0xff, 0xfe]);
        fs::write(&bad_utf8, &bytes).expect("write invalid utf8");
        assert!(talent_use_counts(root.path(), None).is_empty());
        assert_eq!(failed_count_for_day(root.path(), "20260901"), 0);
    }

    #[test]
    fn failed_count_for_day_matches_uses_for_day_and_handles_missing_dir_and_bad_utf8() {
        let root = tempfile::tempdir().expect("journal");
        let talents = root.path().join("talents");
        fs::create_dir_all(talents.join("demo")).expect("active dir");

        // Missing file -> 0
        assert_eq!(failed_count_for_day(root.path(), "20260901"), 0);

        // Directory at talents/{day}.jsonl -> 0
        fs::create_dir_all(talents.join("20260902.jsonl")).expect("dir at file path");
        assert_eq!(failed_count_for_day(root.path(), "20260902"), 0);

        // Active run in subdirectory never contributes to failed count, while mixed rows match uses_for_day.
        fs::write(
            talents.join("demo/1767268800000_active.jsonl"),
            r#"{"event":"request","use_id":"1767268800000","name":"demo","day":"20260903","ts":1000}"#,
        )
        .expect("active run");
        fs::write(
            talents.join("20260903.jsonl"),
            concat!(
                r#"{"use_id":"1","name":"demo","status":"error","facet":"work"}"#,
                "\n",
                r#"{"agent_id":"2","name":"demo","status":"unknown","facet":"home"}"#,
                "\n",
                r#"{"use_id":null,"name":"demo","status":"error"}"#,
                "\n",
                r#"{"use_id":"3","name":"demo","status":"completed"}"#,
                "\n",
                r#"{"use_id":"4","name":"facet_newsletter","status":"error"}"#,
                "\n",
                r#"{"name":"demo","status":"error"}"#,
                "\n",
            ),
        )
        .expect("day file");

        let expected = uses_for_day(root.path(), "20260903", None)
            .iter()
            .filter(|use_info| use_info.get("failed").and_then(Value::as_bool) == Some(true))
            .count();
        assert_eq!(expected, 3);
        assert_eq!(failed_count_for_day(root.path(), "20260903"), expected);

        // Invalid UTF-8 day file -> 0 (matches uses_for_day).
        fs::write(
            talents.join("20260904.jsonl"),
            b"{\"use_id\":\"1\",\"name\":\"demo\",\"status\":\"error\"}\n\xff\xfe",
        )
        .expect("bad utf8 day file");
        assert_eq!(failed_count_for_day(root.path(), "20260904"), 0);
        assert!(uses_for_day(root.path(), "20260904", None).is_empty());
    }

    #[test]
    fn talent_count_cache_hits_invalidates_evicts_and_respects_racy_mtime_and_scopes() {
        let cache = Mutex::new(TalentCountCache::default());
        let root = tempfile::tempdir().expect("journal");
        let canonical_talents = normalize_journal_key(root.path()).join("talents");
        let talents = root.path().join("talents");
        fs::create_dir_all(&talents).expect("talents");

        let now = SystemTime::now();
        let nov = talents.join("20261115.jsonl");
        let dec1 = talents.join("20261201.jsonl");
        let dec2 = talents.join("20261202.jsonl");
        let canon = |name: &str| canonical_talents.join(name);

        write_aged(&nov, b"{\"name\":\"brief\",\"facet\":\"work\"}\n", 60, now);
        write_aged(&dec1, b"{\"name\":\"brief\",\"facet\":\"home\"}\n", 60, now);
        write_aged(&dec2, b"{\"name\":\"brief\",\"facet\":\"play\"}\n", 60, now);

        // Cold call parses all 3 files; second unchanged call parses 0.
        let (first, parses_1) = talent_use_counts_with_stats(&cache, root.path(), None, now);
        assert_eq!(parses_1, 3);
        let (second, parses_2) = talent_use_counts_with_stats(&cache, root.path(), None, now);
        assert_eq!(parses_2, 0);
        assert_eq!(first, second);

        // Appending to one aged day file parses exactly 1 file.
        write_aged(
            &dec1,
            b"{\"name\":\"brief\",\"facet\":\"home\"}\n{\"name\":\"brief\",\"facet\":\"work\"}\n",
            50,
            now,
        );
        let (after_append, parses_append) =
            talent_use_counts_with_stats(&cache, root.path(), None, now);
        assert_eq!(parses_append, 1);
        assert_eq!(after_append["20261201"]["home"], 1);
        assert_eq!(after_append["20261201"]["work"], 1);

        // Insert-time racy-mtime falsification:
        // Write dec_racy with mtime within 2 s of `now`, scan at `now` (must NOT insert into cache),
        // then advance clock > 2 s past mtime without touching the file; next scan MUST still parse it once.
        let dec_racy = talents.join("20261203.jsonl");
        write_aged(
            &dec_racy,
            b"{\"name\":\"brief\",\"facet\":\"racy\"}\n",
            1,
            now,
        );
        let (racy_res, parses_racy_1) =
            talent_use_counts_with_stats(&cache, root.path(), None, now);
        assert_eq!(parses_racy_1, 1);
        assert_eq!(racy_res["20261203"]["racy"], 1);
        assert!(!cached_file_paths(&cache, root.path()).contains(&canon("20261203.jsonl")));
        let later = now + Duration::from_secs(10);
        let (racy_res_2, parses_racy_2) =
            talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert_eq!(
            parses_racy_2, 1,
            "racy file must not have been cached on the first scan"
        );
        assert_eq!(racy_res_2["20261203"]["racy"], 1);
        let (_, parses_racy_3) = talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert_eq!(
            parses_racy_3, 0,
            "settled file is cached after first aged scan"
        );
        assert!(cached_file_paths(&cache, root.path()).contains(&canon("20261203.jsonl")));

        // Same-length in-place rewrite with preserved mtime on Unix (ctime changes).
        // Retry briefly if the kernel's coarse timestamp clock hasn't ticked yet.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let before_meta = fs::metadata(&dec2).expect("meta");
            let preserved_mtime = FileTime::from_last_modification_time(&before_meta);
            let before_ctime = (before_meta.ctime(), before_meta.ctime_nsec());
            let before_bytes = b"{\"name\":\"brief\",\"facet\":\"play\"}\n";
            let after_bytes = b"{\"name\":\"brief\",\"facet\":\"work\"}\n";
            assert_eq!(before_bytes.len(), after_bytes.len());
            let mut ctime_changed = false;
            for _ in 0..10 {
                fs::write(&dec2, after_bytes).expect("same-len rewrite");
                filetime::set_file_mtime(&dec2, preserved_mtime).expect("restore mtime");
                let after_meta = fs::metadata(&dec2).expect("after meta");
                if (after_meta.ctime(), after_meta.ctime_nsec()) != before_ctime {
                    ctime_changed = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(ctime_changed, "ctime must advance after rewrite");
            let (rewritten, parses_rewrite) =
                talent_use_counts_with_stats(&cache, root.path(), None, later);
            assert_eq!(
                parses_rewrite, 1,
                "ctime change must invalidate same-len rewrite"
            );
            assert_eq!(rewritten["20261202"].get("play"), None);
            assert_eq!(rewritten["20261202"].get("work"), Some(&1));
        }

        // Truncate/shrink & transition to facet_newsletter-only omits the day.
        write_aged(
            &dec2,
            b"{\"name\":\"facet_newsletter\",\"facet\":\"work\"}\n",
            40,
            later,
        );
        let (nl_only, parses_nl) = talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert_eq!(parses_nl, 1);
        assert!(!nl_only.contains_key("20261202"));

        // Month-scoped scan evicts vanished 202612 files without wiping 202611 cache.
        fs::remove_file(&dec_racy).expect("remove dec_racy");
        let (dec_only, parses_dec) =
            talent_use_counts_with_stats(&cache, root.path(), Some("202612"), later);
        assert_eq!(parses_dec, 0);
        assert!(!dec_only.contains_key("20261203"));
        assert!(!dec_only.contains_key("20261115"));
        assert!(!cached_file_paths(&cache, root.path()).contains(&canon("20261203.jsonl")));
        assert!(cached_file_paths(&cache, root.path()).contains(&canon("20261115.jsonl")));
        let (full_after_dec, parses_after_dec) =
            talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert_eq!(
            parses_after_dec, 0,
            "month-scoped scan must not evict sibling month 202611"
        );
        assert_eq!(full_after_dec["20261115"]["work"], 1);
        assert!(!full_after_dec.contains_key("20261203"));

        // Invalid UTF-8 rewrite evicts previously cached aged entry cross-platform.
        assert!(cached_file_paths(&cache, root.path()).contains(&canon("20261201.jsonl")));
        write_aged(&dec1, &[0xff, 0xfe, 0xfd], 40, later);
        let (after_bad_utf8, parses_bad_utf8) =
            talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert_eq!(parses_bad_utf8, 0);
        assert!(!after_bad_utf8.contains_key("20261201"));
        assert!(
            !cached_file_paths(&cache, root.path()).contains(&canon("20261201.jsonl")),
            "invalid UTF-8 must evict cached entry"
        );

        // Replacement by a directory evicts previously cached aged entry.
        write_aged(
            &dec1,
            b"{\"name\":\"brief\",\"facet\":\"restored\"}\n",
            40,
            later,
        );
        let (restored, parses_restored) =
            talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert_eq!(parses_restored, 1);
        assert_eq!(restored["20261201"]["restored"], 1);
        assert!(cached_file_paths(&cache, root.path()).contains(&canon("20261201.jsonl")));
        fs::remove_file(&dec1).expect("remove file");
        fs::create_dir_all(&dec1).expect("replace with dir");
        let (after_dir, _) = talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert!(!after_dir.contains_key("20261201"));
        assert!(
            !cached_file_paths(&cache, root.path()).contains(&canon("20261201.jsonl")),
            "directory replacement must evict cached entry"
        );
        fs::remove_dir_all(&dec1).expect("cleanup dir");

        // Non-root unreadable file evicts previously cached aged entry on Unix.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perm_file = talents.join("20261204.jsonl");
            write_aged(
                &perm_file,
                b"{\"name\":\"brief\",\"facet\":\"secret\"}\n",
                40,
                later,
            );
            let (before_unreadable, parses_perm) =
                talent_use_counts_with_stats(&cache, root.path(), None, later);
            assert_eq!(parses_perm, 1);
            assert_eq!(before_unreadable["20261204"]["secret"], 1);
            assert!(cached_file_paths(&cache, root.path()).contains(&canon("20261204.jsonl")));
            fs::set_permissions(&perm_file, fs::Permissions::from_mode(0o000)).expect("chmod 000");
            if fs::read_to_string(&perm_file).is_err() {
                let (after_unreadable, _) =
                    talent_use_counts_with_stats(&cache, root.path(), None, later);
                assert!(!after_unreadable.contains_key("20261204"));
                assert!(
                    !cached_file_paths(&cache, root.path()).contains(&canon("20261204.jsonl")),
                    "unreadable file must evict cached entry"
                );
            }
            fs::set_permissions(&perm_file, fs::Permissions::from_mode(0o644))
                .expect("restore perms");
        }

        // Month-scoped read_dir failure evicts only the queried month and retains sibling months.
        fs::remove_dir_all(&talents).expect("remove talents dir");
        let (after_month_rm, parses_month_rm) =
            talent_use_counts_with_stats(&cache, root.path(), Some("202612"), later);
        assert_eq!(parses_month_rm, 0);
        assert!(after_month_rm.is_empty());
        let cached_after_month_rm = cached_file_paths(&cache, root.path());
        assert!(
            cached_after_month_rm.contains(&canon("20261115.jsonl")),
            "month-scoped read_dir failure must retain sibling month entries"
        );
        assert!(
            !cached_after_month_rm.iter().any(|p| p
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("202612"))),
            "month-scoped read_dir failure must evict queried month entries"
        );

        // Full read_dir failure evicts all remaining cached entries.
        let (after_rm_dir, parses_rm_dir) =
            talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert_eq!(parses_rm_dir, 0);
        assert!(after_rm_dir.is_empty());
        assert!(cached_file_paths(&cache, root.path()).is_empty());

        // Recreating with identical content must re-parse because removal evicted cache.
        fs::create_dir_all(&talents).expect("recreate talents");
        write_aged(
            &nov,
            b"{\"name\":\"brief\",\"facet\":\"work\"}\n",
            60,
            later,
        );
        let (after_recreate, parses_recreate) =
            talent_use_counts_with_stats(&cache, root.path(), None, later);
        assert_eq!(parses_recreate, 1);
        assert_eq!(after_recreate["20261115"]["work"], 1);
    }

    #[test]
    fn talent_count_cache_invalidates_on_whole_journal_restore_and_rejects_stale_merge() {
        use solstone_core_journal_io::whole_journal_restore::{
            WholeJournalRestoreSource, clear_whole_journal_restore, publish_whole_journal_restore,
        };
        use std::sync::Barrier;

        let cache = Arc::new(Mutex::new(TalentCountCache::default()));
        let root = tempfile::tempdir().expect("journal");
        let talents = root.path().join("talents");
        fs::create_dir_all(&talents).expect("talents");
        let now = SystemTime::now();
        let day = talents.join("20261210.jsonl");
        let day2 = talents.join("20261211.jsonl");
        write_aged(&day, b"{\"name\":\"brief\",\"facet\":\"v1\"}\n", 60, now);

        // Warm cache at gen 0.
        let (warm, parses_warm) = talent_use_counts_with_stats(&cache, root.path(), None, now);
        assert_eq!(parses_warm, 1);
        assert_eq!(warm["20261210"]["v1"], 1);
        let (_, parses_hit) = talent_use_counts_with_stats(&cache, root.path(), None, now);
        assert_eq!(parses_hit, 0);

        // Same-stamp negative control: bump restore generation WITHOUT touching any file on disk.
        let snap1 = "a".repeat(64);
        let source = WholeJournalRestoreSource::Byo {
            repository: "test-repo".to_owned(),
            backend: "local".to_owned(),
        };
        let restore1 = publish_whole_journal_restore(root.path(), &source, &snap1, "all")
            .expect("publish restore 1");

        // Interleaved barrier test BEFORE gen 1 is warmed:
        // Thread A actually parses `day` (`v1`, `bg_parses == 1`, non-empty `updates`) at gen 1
        // and pauses right before commit; main thread clears restore (advancing to gen 2),
        // writes `v2` + a second settled file `20261211.jsonl` (absent from thread A's
        // `seen_paths`), and warms gen 2; thread A resumes and must neither overwrite `v2` with
        // its stale `updates` nor evict `20261211.jsonl` via its stale `seen_paths`.
        let entered = Arc::new(Barrier::new(2));
        let proceed = Arc::new(Barrier::new(2));
        let entered_bg = Arc::clone(&entered);
        let proceed_bg = Arc::clone(&proceed);
        let cache_bg = Arc::clone(&cache);
        let path_bg = root.path().to_path_buf();
        let handle = std::thread::spawn(move || {
            let hook = move || {
                entered_bg.wait();
                proceed_bg.wait();
            };
            talent_use_counts_inner(&cache_bg, &path_bg, None, now, Some(&hook))
        });

        entered.wait();
        clear_whole_journal_restore(root.path(), &restore1).expect("clear restore 1");
        write_aged(&day, b"{\"name\":\"brief\",\"facet\":\"v2\"}\n", 50, now);
        write_aged(
            &day2,
            b"{\"name\":\"brief\",\"facet\":\"extra\"}\n",
            50,
            now,
        );
        let (gen2_counts, gen2_parses) =
            talent_use_counts_with_stats(&cache, root.path(), None, now);
        assert_eq!(gen2_parses, 2);
        assert_eq!(gen2_counts["20261210"].get("v2"), Some(&1));
        assert_eq!(gen2_counts["20261210"].get("v1"), None);
        assert_eq!(gen2_counts["20261211"].get("extra"), Some(&1));

        proceed.wait();
        let (bg_counts, bg_parses) = handle.join().expect("in-flight scan finishes");
        assert_eq!(
            bg_parses, 1,
            "background gen 1 scan must actually parse v1 so its updates vec is non-empty"
        );
        assert_eq!(bg_counts["20261210"].get("v1"), Some(&1));

        // Gen 2 entry must still hold both v2 and extra with 0 re-parses (stale gen 1 writeback rejected).
        let (after_race, parses_after_race) =
            talent_use_counts_with_stats(&cache, root.path(), None, now);
        assert_eq!(
            parses_after_race, 0,
            "in-flight gen 1 scan must not corrupt or evict gen 2 cache entries"
        );
        assert_eq!(after_race["20261210"].get("v2"), Some(&1));
        assert_eq!(after_race["20261210"].get("v1"), None);
        assert_eq!(after_race["20261211"].get("extra"), Some(&1));
    }

    #[test]
    fn talent_count_cache_handles_concurrent_scans_and_lru_journal_cap() {
        let now = SystemTime::now();
        let cache = Arc::new(Mutex::new(TalentCountCache::default()));

        // Concurrent /index and /stats scans across 8 threads.
        let shared = tempfile::tempdir().expect("shared journal");
        let talents = shared.path().join("talents");
        fs::create_dir_all(&talents).expect("talents");
        for (day, facet) in [
            ("20261101", "nov"),
            ("20261201", "dec1"),
            ("20261202", "dec2"),
        ] {
            write_aged(
                &talents.join(format!("{day}.jsonl")),
                format!("{{\"name\":\"brief\",\"facet\":\"{facet}\"}}\n").as_bytes(),
                60,
                now,
            );
        }
        let handles: Vec<_> = (0..8)
            .map(|idx| {
                let root = shared.path().to_path_buf();
                let cache = Arc::clone(&cache);
                std::thread::spawn(move || {
                    for _ in 0..10 {
                        let month = if idx % 2 == 0 { None } else { Some("202612") };
                        let (counts, _) = talent_use_counts_with_stats(&cache, &root, month, now);
                        assert_eq!(counts["20261201"]["dec1"], 1);
                        assert_eq!(counts["20261202"]["dec2"], 1);
                        if month.is_none() {
                            assert_eq!(counts["20261101"]["nov"], 1);
                        }
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("concurrent thread");
        }

        // LRU cap: touch 17 distinct journals while keeping `active` recently used;
        // `active` must stay resident (0 parses) while total entries stay <= MAX_CACHED_JOURNALS.
        let active = tempfile::tempdir().expect("active journal");
        fs::create_dir_all(active.path().join("talents")).expect("active talents");
        write_aged(
            &active.path().join("talents/20261201.jsonl"),
            b"{\"name\":\"brief\",\"facet\":\"active\"}\n",
            60,
            now,
        );
        let (_, parses_init) = talent_use_counts_with_stats(&cache, active.path(), None, now);
        assert_eq!(parses_init, 1);

        let others: Vec<_> = (0..MAX_CACHED_JOURNALS)
            .map(|i| {
                let dir = tempfile::tempdir().expect("other journal");
                fs::create_dir_all(dir.path().join("talents")).expect("talents");
                write_aged(
                    &dir.path().join("talents/20261201.jsonl"),
                    format!("{{\"name\":\"brief\",\"facet\":\"j{i}\"}}\n").as_bytes(),
                    60,
                    now,
                );
                dir
            })
            .collect();

        for (i, other) in others.iter().enumerate() {
            let _ = talent_use_counts_with_stats(&cache, other.path(), None, now);
            if i == MAX_CACHED_JOURNALS / 2 {
                // Re-touch active so it stays strictly newer than the oldest `others[0]`.
                let (_, p) = talent_use_counts_with_stats(&cache, active.path(), None, now);
                assert_eq!(p, 0);
            }
        }

        let (_, parses_active_after_17) =
            talent_use_counts_with_stats(&cache, active.path(), None, now);
        assert_eq!(
            parses_active_after_17, 0,
            "recently used active journal must remain resident under 17-journal churn"
        );
        let cache_len = cache.lock().expect("cache lock").journals.len();
        assert!(cache_len <= MAX_CACHED_JOURNALS);
    }
}
