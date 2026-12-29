// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
};

use axum::{
    Extension,
    extract::{Path as AxumPath, Query, State},
    http::StatusCode,
    response::Response,
};
use serde_json::{Map, Value, json};
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{ENGLISH, strings, text},
};

use crate::{
    AppState,
    http::{error, import_not_found, json as json_response},
    imports::source_icon,
    mobile_import_contract::ImportReasonCode,
};

fn read_jsonl(path: &Path) -> Result<Vec<Value>, std::io::Error> {
    let text = fs::read_to_string(path)?;
    let mut items = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(line)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        items.push(val);
    }
    Ok(items)
}

fn source_type(root: &Path, directory: &Path) -> Result<String, std::io::Error> {
    if let Some(value) = json_from_file(root, &directory.join("imported.json"))? {
        if let Some(st) = value
            .get("source_type")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            return Ok(st.to_owned());
        }
        if let Some(imp) = value
            .get("importer")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            return Ok(imp.to_owned());
        }
    }
    if let Some(value) = json_from_file(root, &directory.join("manifest.json"))?
        && let Some(st) = value
            .get("source_type")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    {
        return Ok(st.to_owned());
    }
    if let Some(value) = json_from_file(root, &directory.join("import.json"))?
        && let Some(st) = value
            .get("source_type")
            .or_else(|| value.get("source"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    {
        return Ok(st.to_owned());
    }
    Ok(String::new())
}

fn backfill_type(source_type: &str) -> &'static str {
    match source_type {
        "ics" => "event",
        "kindle" => "highlight_group",
        "obsidian" => "note",
        _ => "conversation",
    }
}

/// Project manifest rows from imported metadata without persisting a cache on read.
fn derive_content_items(
    root: &Path,
    timestamp: &str,
) -> Result<Option<Vec<Value>>, std::io::Error> {
    let directory = root.join("imports").join(timestamp);
    let imported_path = directory.join("imported.json");
    if !imported_path.exists() {
        return Ok(None);
    }
    let imported_path = contained_file(root, &imported_path)?;
    let imported: Value = serde_json::from_str(&fs::read_to_string(&imported_path)?)
        .map_err(std::io::Error::other)?;
    let source_type = imported
        .get("source_type")
        .and_then(Value::as_str)
        .unwrap_or("");
    let files = imported
        .get("all_created_files")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut entries = Vec::new();
    let mut index = 0usize;
    for original in files {
        let Some(original) = original.as_str() else {
            continue;
        };
        let candidate = PathBuf::from(original);
        let path = if candidate.exists() {
            candidate
        } else {
            root.join(original.trim_start_matches('/'))
        };
        if !path.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("referenced created file does not exist: {}", path.display()),
            ));
        }
        let path = contained_file(root, &path)?;
        let parts: Vec<_> = path
            .components()
            .map(|item| item.as_os_str().to_string_lossy().into_owned())
            .collect();
        let key = parts.iter().rev().nth(1).cloned().unwrap_or_default();
        let day = [parts.iter().rev().nth(3), parts.iter().rev().nth(2)]
            .into_iter()
            .flatten()
            .find(|item| item.len() == 8 && item.bytes().all(|byte| byte.is_ascii_digit()))
            .cloned()
            .unwrap_or_default();
        let segments = if !day.is_empty() && !key.is_empty() {
            json!([{"day": day, "key": key}])
        } else {
            json!([])
        };
        if path.extension().is_some_and(|ext| ext == "jsonl") {
            let text = fs::read_to_string(&path)?;
            let lines: Vec<_> = text.trim().split('\n').collect();
            if lines.len() < 2 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "jsonl file has less than 2 lines",
                ));
            }
            let header: Value = serde_json::from_str(lines[0])
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            let mut messages: Vec<Value> = Vec::new();
            for line in &lines[1..] {
                let msg: Value = serde_json::from_str(line)
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
                messages.push(msg);
            }
            if messages.is_empty() {
                continue;
            }
            let preview = messages
                .iter()
                .find(|item| {
                    matches!(
                        item.get("speaker").and_then(Value::as_str),
                        Some("You" | "Human")
                    )
                })
                .and_then(|item| item.get("text").and_then(Value::as_str))
                .unwrap_or("")
                .chars()
                .take(200)
                .collect::<String>();
            let (title, fallback_title) = match header
                .get("topics")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
            {
                Some(topic) => (topic.to_owned(), false),
                None if preview.is_empty() => ("Conversation segment".to_owned(), true),
                None => (preview.chars().take(80).collect::<String>(), false),
            };
            let mut entry = json!({"id": format!("seg-{index}"), "title": title, "date": day, "type": "conversation", "preview": preview, "meta": {"message_count": messages.len()}, "segments": segments});
            if fallback_title {
                entry["display"] = json!({"title_fallback": "conversation_segment"});
            }
            entries.push(entry);
            index += 1;
        } else if path.extension().is_some_and(|ext| ext == "md") {
            let text = fs::read_to_string(&path)?;
            let sections = text.strip_prefix("## ").unwrap_or(&text);
            for section in sections.split("\n## ") {
                let section = section.trim();
                if section.is_empty() {
                    continue;
                }
                let (title, body) = section.split_once('\n').unwrap_or((section, ""));
                entries.push(json!({"id": format!("item-{index}"), "title": title.trim(), "date": day, "type": backfill_type(source_type), "preview": body.trim().chars().take(200).collect::<String>(), "meta": {}, "segments": segments}));
                index += 1;
            }
        }
    }
    if entries.is_empty() {
        return Ok(None);
    }
    Ok(Some(entries))
}

fn json_from_file(root: &Path, path: &Path) -> Result<Option<Value>, std::io::Error> {
    // Optional metadata may be absent or malformed; refused containment is
    // different, because source identity also controls deletion filtering.
    let path = contained_file(root, path)?;
    Ok(fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok()))
}

fn metadata_read_error(detail: std::io::Error) -> Response {
    error(
        ImportReasonCode::ImportMetadataFailed.status(),
        "journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2",
        ImportReasonCode::ImportMetadataFailed.as_wire(),
        detail.to_string(),
        None,
    )
}

fn image_content_items(
    root: &Path,
    directory: &Path,
) -> Result<Option<Vec<Value>>, std::io::Error> {
    let imported_path = directory.join("imported.json");
    let imported: Value = json_from_file(root, &imported_path)?.unwrap_or(Value::Null);
    let manifest_path = directory.join("manifest.json");
    let manifest: Value = json_from_file(root, &manifest_path)?.unwrap_or(Value::Null);
    let import_meta: Value =
        json_from_file(root, &directory.join("import.json"))?.unwrap_or(Value::Null);

    let is_image = imported.get("importer").and_then(Value::as_str) == Some("image")
        || manifest.get("source_type").and_then(Value::as_str) == Some("image")
        || import_meta.get("source").and_then(Value::as_str) == Some("image");

    if !is_image {
        return Ok(None);
    }

    let filename = import_meta.get("original_filename").and_then(Value::as_str);
    let title = filename.unwrap_or("Image import");

    let Some(segments) = imported.get("segments").and_then(Value::as_array) else {
        return Ok(None);
    };

    let mut items = Vec::new();
    for (idx, seg) in segments.iter().enumerate() {
        let day = seg.get("day").and_then(Value::as_str).unwrap_or("");
        let key = seg.get("segment").and_then(Value::as_str).unwrap_or("");
        let stream = seg
            .get("stream")
            .and_then(Value::as_str)
            .unwrap_or("import.image");
        if !day.is_empty() && !key.is_empty() {
            let mut item = json!({
                "id": format!("item_{idx}"),
                "title": title,
                "date": day,
                "type": "image",
                "stream": stream,
                "segments": [{"day": day, "key": key, "stream": stream}],
            });
            if filename.is_none() {
                item["display"] = json!({"title_fallback": "image"});
            }
            items.push(item);
        }
    }
    Ok(if items.is_empty() { None } else { Some(items) })
}

/// Audio has no `content_manifest.jsonl` writer and no `manifest.json`, so its gate has
/// only the one live disjunct `image_content_items` also has: `import.json`'s `source`
/// field, planted at upload time by `source_for()` and never overwritten by admission.
fn audio_content_items(
    root: &Path,
    directory: &Path,
) -> Result<Option<Vec<Value>>, std::io::Error> {
    let imported_path = directory.join("imported.json");
    let imported: Value = json_from_file(root, &imported_path)?.unwrap_or(Value::Null);
    let import_meta: Value =
        json_from_file(root, &directory.join("import.json"))?.unwrap_or(Value::Null);

    let is_audio = import_meta.get("source").and_then(Value::as_str) == Some("audio");
    if !is_audio {
        return Ok(None);
    }

    let filename = import_meta.get("original_filename").and_then(Value::as_str);
    let title = filename.unwrap_or("Audio import");

    let Some(segments) = imported.get("segments").and_then(Value::as_array) else {
        return Ok(None);
    };

    let mut items = Vec::new();
    for (idx, seg) in segments.iter().enumerate() {
        let day = seg.get("day").and_then(Value::as_str).unwrap_or("");
        let key = seg.get("segment").and_then(Value::as_str).unwrap_or("");
        let stream = seg
            .get("stream")
            .and_then(Value::as_str)
            .unwrap_or("import.audio");
        if !day.is_empty() && !key.is_empty() {
            let mut item = json!({
                "id": format!("item_{idx}"),
                "title": title,
                "date": day,
                "type": "audio",
                "stream": stream,
                "segments": [{"day": day, "key": key, "stream": stream}],
            });
            if filename.is_none() {
                item["display"] = json!({"title_fallback": "audio"});
            }
            items.push(item);
        }
    }
    Ok(if items.is_empty() { None } else { Some(items) })
}

fn content_manifest(root: &Path, timestamp: &str) -> Result<(PathBuf, Vec<Value>), Box<Response>> {
    if timestamp.is_empty() || timestamp.contains(['/', '\\']) || matches!(timestamp, "." | "..") {
        return Err(Box::new(import_not_found("Import not found")));
    }
    let directory = root.join("imports").join(timestamp);
    if !directory.exists() {
        return Err(Box::new(import_not_found("Import not found")));
    }
    let directory = contained_file(root, &directory)
        .map_err(|_| Box::new(import_not_found("Import not found")))?;
    let manifest = directory.join("content_manifest.jsonl");
    if manifest.exists() {
        let mut items = contained_file(root, &manifest)
            .and_then(|path| read_jsonl(&path))
            .map_err(|_| {
                Box::new(error(
                    ImportReasonCode::ImportMetadataFailed.status(),
                    "journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2",
                    ImportReasonCode::ImportMetadataFailed.as_wire(),
                    "Failed to read manifest".to_owned(),
                    None,
                ))
            })?;
        for item in &mut items {
            let item_type = item
                .get("type")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let has_stream = item.get("stream").is_some();
            let is_doc = matches!(item_type.as_deref(), Some("document" | "pdf"));

            if is_doc {
                if !has_stream {
                    item["stream"] = json!("import.document");
                }
                if let Some(segments) = item.get_mut("segments").and_then(Value::as_array_mut) {
                    for seg in segments {
                        if seg.get("stream").is_none() {
                            seg["stream"] = json!("import.document");
                        }
                    }
                }
            }
        }
        let source_type =
            source_type(root, &directory).map_err(|e| Box::new(metadata_read_error(e)))?;
        items.retain(|item| !names_deleted_segment(root, &source_type, item));
        return Ok((directory, items));
    }

    if let Some(items) =
        image_content_items(root, &directory).map_err(|e| Box::new(metadata_read_error(e)))?
    {
        return Ok((directory, items));
    }

    if let Some(items) =
        audio_content_items(root, &directory).map_err(|e| Box::new(metadata_read_error(e)))?
    {
        return Ok((directory, items));
    }

    match derive_content_items(root, timestamp) {
        Ok(Some(items)) => Ok((directory, items)),
        // `import_not_found`'s fixed "that import isn't in your journal." is wrong here:
        // the import exists and is visible in the list, it just has nothing browsable.
        Ok(None) => Err(Box::new(error(
            StatusCode::NOT_FOUND,
            "journal.window.import.response.error.there.s.nothing.to.browse.for",
            "import_content_unavailable",
            "No content available".to_owned(),
            None,
        ))),
        Err(error_detail) => Err(Box::new(error(
            ImportReasonCode::ImportMetadataFailed.status(),
            "journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2",
            ImportReasonCode::ImportMetadataFailed.as_wire(),
            error_detail.to_string(),
            None,
        ))),
    }
}

pub(crate) async fn list(
    State(state): State<AppState>,
    AxumPath(timestamp): AxumPath<String>,
    Query(query): Query<HashMap<String, String>>,
    selected_locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = selected_locale.map_or(ENGLISH, |Extension(locale)| locale.0);
    let (directory, items) = match content_manifest(&state.root, &timestamp) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    let mut source_type = match source_type(&state.root, &directory) {
        Ok(value) => value,
        Err(error) => return metadata_read_error(error),
    };
    if source_type.is_empty()
        && let Some(first) = items.first()
    {
        if let Some(t) = first
            .get("type")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            source_type = if t == "pdf" {
                "document".to_owned()
            } else {
                t.to_owned()
            };
        } else if let Some(stream) = first.get("stream").and_then(Value::as_str) {
            if let Some(stripped) = stream.strip_prefix("import.") {
                source_type = stripped.to_owned();
            } else {
                source_type = stream.to_owned();
            }
        }
    }
    let source_display = crate::imports::source_display_localized(locale, &source_type)
        .unwrap_or_else(|| source_type.clone());
    let mut months = BTreeMap::<String, usize>::new();
    for item in &items {
        if let Some(date) = item
            .get("date")
            .and_then(Value::as_str)
            .filter(|date| date.len() >= 6)
        {
            *months.entry(date[..6].to_owned()).or_default() += 1;
        }
    }
    let month = query.get("month").map(String::as_str).unwrap_or("");
    let search = query
        .get("q")
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();
    let filtered: Vec<Value> = items
        .into_iter()
        .filter(|item| {
            let date = item.get("date").and_then(Value::as_str).unwrap_or("");
            let title = item
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            let preview = item
                .get("preview")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            (month.is_empty() || date.starts_with(month))
                && (search.is_empty() || title.contains(&search) || preview.contains(&search))
        })
        .collect();
    let page = query
        .get("page")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = query
        .get("per_page")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(50)
        .clamp(1, 100);
    let total = filtered.len();
    let page_items: Vec<Value> = filtered
        .into_iter()
        .skip((page - 1) * per_page)
        .take(per_page)
        .map(|mut item| {
            if item.get("keep").is_some()
                && let Some(summary) = item.as_object_mut()
            {
                summary.remove("body");
                summary.remove("keep");
            }
            if item.get("blog_text").is_some()
                && let Some(summary) = item.as_object_mut()
            {
                summary.remove("entry");
                summary.remove("blog_text");
                summary.remove("media_digests");
            }
            project_manifest_item(&mut item, locale);
            item
        })
        .collect();
    json_response(
        StatusCode::OK,
        json!({"items": page_items, "total": total, "page": page, "per_page": per_page, "pages": if total == 0 { 0 } else { total.div_ceil(per_page) }, "months": months, "source_type": source_type, "source_display": source_display, "source_icon_svg": source_icon(&source_type)}),
    )
}

/// An event's time is stored as finished English text, on its own and at the
/// start of a preview made from it.
fn show_stored_times(item: &mut Map<String, Value>, locale: &str) {
    let Some(stored) = item
        .get("meta")
        .and_then(|meta| meta.get("time_range"))
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return;
    };
    let shown = solstone_core_convey_http::window_catalog::stored_clocks(locale, &stored);
    if let Some(rest) = item
        .get("preview")
        .and_then(Value::as_str)
        .and_then(|preview| preview.strip_prefix(stored.as_str()))
        .filter(|rest| rest.is_empty() || rest.starts_with(" · "))
    {
        let preview = format!("{shown}{rest}");
        item.insert("preview".to_owned(), json!(preview));
    }
    if let Some(meta) = item.get_mut("meta").and_then(Value::as_object_mut) {
        meta.insert("time_range".to_owned(), json!(shown));
    }
}

fn project_manifest_item(item: &mut Value, locale: &str) {
    let Some(obj) = item.as_object_mut() else {
        return;
    };
    let display = obj.remove("display");
    let locale = solstone_core_convey_http::window_catalog::packaged_locale(Some(locale));
    if locale == ENGLISH {
        return;
    }
    show_stored_times(obj, locale);
    let Some(Value::Object(display)) = display else {
        return;
    };
    match display.get("title_fallback").and_then(Value::as_str) {
        Some("note") => {
            obj.insert(
                "title".to_owned(),
                json!(text(locale, "journal.window.import.content.fallback.note")),
            );
        }
        Some("conversation_numbered") => {
            if let Some(number) = display.get("number").and_then(Value::as_u64) {
                let number_text = number.to_string();
                obj.insert(
                    "title".to_owned(),
                    json!(strings(
                        locale,
                        "journal.window.import.content.fallback.conversation.numbered",
                        [("number", number_text.as_str())],
                    )),
                );
            }
        }
        Some("activity_numbered") => {
            if let Some(number) = display.get("number").and_then(Value::as_u64) {
                let number_text = number.to_string();
                obj.insert(
                    "title".to_owned(),
                    json!(strings(
                        locale,
                        "journal.window.import.content.fallback.activity.numbered",
                        [("number", number_text.as_str())],
                    )),
                );
            }
        }
        Some("conversation_segment") => {
            obj.insert(
                "title".to_owned(),
                json!(text(
                    locale,
                    "journal.window.import.content.fallback.conversation.segment"
                )),
            );
        }
        Some("image") => {
            obj.insert(
                "title".to_owned(),
                json!(text(locale, "journal.window.import.content.fallback.image")),
            );
        }
        Some("audio") => {
            obj.insert(
                "title".to_owned(),
                json!(text(locale, "journal.window.import.content.fallback.audio")),
            );
        }
        Some("event_untitled") => {
            obj.insert(
                "title".to_owned(),
                json!(text(
                    locale,
                    "journal.window.import.content.fallback.event.untitled"
                )),
            );
        }
        _ => {}
    }
    use solstone_core_format::stored_markdown::imported::{
        EventRecurrence, render_event_preview_days,
    };
    let localized_recurrence = display
        .get("recurrence")
        .and_then(|value| serde_json::from_value::<EventRecurrence>(value.clone()).ok())
        .map(|rule| rule.render(locale));
    if let Some(ref recurrence) = localized_recurrence
        && let Some(meta) = obj.get_mut("meta").and_then(Value::as_object_mut)
    {
        meta.insert("recurrence".to_owned(), json!(recurrence));
    }
    let preview_from_meta = display
        .get("preview_from_meta")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let all_day_days = display.get("all_day_days").and_then(Value::as_i64);
    let has_attendee_list = obj
        .get("meta")
        .and_then(Value::as_object)
        .and_then(|meta| meta.get("attendee_names"))
        .and_then(Value::as_array)
        .is_some_and(|names| names.iter().filter_map(Value::as_str).count() >= 2);
    if preview_from_meta
        && (all_day_days.is_some() || localized_recurrence.is_some() || has_attendee_list)
    {
        let mut parts = Vec::new();
        let raw_recurrence = obj
            .get("meta")
            .and_then(Value::as_object)
            .and_then(|meta| meta.get("recurrence"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        if let Some(meta) = obj.get("meta").and_then(Value::as_object) {
            if let Some(range) = meta.get("time_range").and_then(Value::as_str) {
                parts.push(range.to_owned());
            }
            if let Some(days) = all_day_days {
                parts.push(render_event_preview_days(locale, days));
            }
            if let Some(location) = meta.get("location").and_then(Value::as_str) {
                parts.push(location.to_owned());
            }
            if let Some(names) = meta.get("attendee_names").and_then(Value::as_array) {
                let names = names.iter().filter_map(Value::as_str).collect::<Vec<_>>();
                let joined = solstone_core_convey_http::window_catalog::list(locale, &names);
                if !joined.is_empty() {
                    parts.push(joined);
                }
            }
        }
        if let Some(recurrence) = localized_recurrence.or(raw_recurrence) {
            parts.push(recurrence);
        }
        let preview: String = parts.join(" · ").chars().take(200).collect();
        obj.insert("preview".to_owned(), json!(preview));
    }
}

pub(crate) async fn detail(
    State(state): State<AppState>,
    AxumPath((timestamp, item_id)): AxumPath<(String, String)>,
    selected_locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = selected_locale.map_or(ENGLISH, |Extension(locale)| locale.0);
    let (directory, items) = match content_manifest(&state.root, &timestamp) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    let Some(mut item) = items
        .into_iter()
        .find(|item| item.get("id").and_then(Value::as_str) == Some(item_id.as_str()))
    else {
        return import_not_found("Item not found");
    };
    let source_type = match source_type(&state.root, &directory) {
        Ok(value) => value,
        Err(error) => return metadata_read_error(error),
    };
    let content = match read_item_content(&state.root, &source_type, &item, locale) {
        Ok(content) => content,
        Err(detail) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "journal.window.import.response.error.that.imported.content.couldn.t.be",
                "import_content_failed",
                detail.to_string(),
                None,
            );
        }
    };
    project_manifest_item(&mut item, locale);
    json_response(StatusCode::OK, json!({"item": item, "content": content}))
}

/// Serve only the numbered original named in a published document's note manifest.
pub(crate) async fn note_asset(
    State(state): State<AppState>,
    AxumPath((day, segment, index)): AxumPath<(String, String, usize)>,
) -> Response {
    use axum::http::header;
    use axum::response::IntoResponse;
    use solstone_core_convey_http::media::MediaBody;
    tokio::task::spawn_blocking(move || {
        let Some(asset) = solstone_core_import_sources::attached_note::open_asset(
            &state.root,
            &day,
            &segment,
            index,
        ) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let Ok(body) = MediaBody::from_reader(asset.file, 0, asset.length) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        // Rasters and named PDF originals open in the viewer. Other files download,
        // with its untrusted filename encoded as an RFC 5987 parameter.
        let name = asset
            .name
            .bytes()
            .map(|b| format!("%{b:02X}"))
            .collect::<String>();
        let disposition = if asset.inline_mime.is_some() {
            "inline"
        } else {
            "attachment"
        };
        Response::builder()
            .status(StatusCode::OK)
            .header(
                header::CONTENT_TYPE,
                asset.inline_mime.unwrap_or("application/octet-stream"),
            )
            .header(header::CONTENT_LENGTH, asset.length)
            .header(
                header::CONTENT_DISPOSITION,
                format!("{disposition}; filename*=UTF-8''{name}"),
            )
            .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
            .header(
                header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; sandbox",
            )
            .header(header::CACHE_CONTROL, "no-store")
            .body(axum::body::Body::new(body))
            .expect("encoded attachment headers")
    })
    .await
    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn contained_file(root: &Path, path: &Path) -> Result<PathBuf, std::io::Error> {
    let canonical_root;
    let relative = match path.strip_prefix(root) {
        Ok(relative) => relative,
        Err(_) if path.is_relative() => path,
        Err(_) => {
            // A previous containment call can have returned Windows' verbatim
            // spelling. Only match the canonical root; do not resolve an
            // arbitrary outside input to make it fit.
            canonical_root = fs::canonicalize(root)?;
            path.strip_prefix(&canonical_root)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::PermissionDenied, e))?
        }
    };
    let parts = relative
        .components()
        .map(|part| match part {
            std::path::Component::Normal(name) => name
                .to_str()
                .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput)),
            _ => Err(std::io::Error::from(std::io::ErrorKind::InvalidInput)),
        })
        .collect::<Result<Vec<_>, _>>()?;
    // Native separators are syntax, while backslashes inside a Unix filename
    // remain part of the name and are still refused by the logical-path API.
    solstone_core_journal_io::contained_path(root, &parts.join("/"))
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::PermissionDenied, e.to_string()))
}

/// The stream a content row's segment lives in: the segment's own, else the
/// row's, else the import's source.
fn segment_stream(segment: &Value, item: &Value, source_type: &str) -> String {
    segment
        .get("stream")
        .and_then(Value::as_str)
        .or_else(|| item.get("stream").and_then(Value::as_str))
        .map(|s| {
            if s.starts_with("import.") {
                s.to_owned()
            } else {
                format!("import.{s}")
            }
        })
        .unwrap_or_else(|| {
            if source_type.starts_with("import.") {
                source_type.to_owned()
            } else {
                format!("import.{source_type}")
            }
        })
}

/// Whether a content row names a segment the owner has deleted since the import.
///
/// A row's title and preview describe its whole conversation or note, so a row
/// that names any deleted segment is left off the page entirely. A segment that
/// can't be checked counts as deleted, so its text never shows. A segment whose
/// name isn't a plain day, stream and key is left to the reader, which refuses it.
fn names_deleted_segment(root: &Path, source_type: &str, item: &Value) -> bool {
    item.get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|segment| {
            let day = segment.get("day").and_then(Value::as_str).unwrap_or("");
            let key = segment.get("key").and_then(Value::as_str).unwrap_or("");
            let stream = segment_stream(segment, item, source_type);
            let Ok(resolved) = solstone_core_segment::SegmentDir::resolve(root, day, key, &stream)
            else {
                return false;
            };
            !matches!(
                solstone_core_segment::owner_deleted(resolved.path()),
                Ok(false)
            )
        })
}

fn read_item_content(
    root: &Path,
    source_type: &str,
    item: &Value,
    locale: &str,
) -> Result<Vec<Value>, std::io::Error> {
    let mut content = Vec::new();
    for segment in item
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let day = segment.get("day").and_then(Value::as_str).unwrap_or("");
        let key = segment.get("key").and_then(Value::as_str).unwrap_or("");
        let stream_name = segment_stream(segment, item, source_type);

        if day.len() != 8
            || !day.bytes().all(|b| b.is_ascii_digit())
            || key.is_empty()
            || key.contains(['/', '\\'])
            || matches!(key, "." | "..")
            || stream_name.contains(['/', '\\'])
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "invalid import segment",
            ));
        }
        let logical_dir = root
            .join("chronicle")
            .join(day)
            .join(&stream_name)
            .join(key);
        let directory = contained_file(root, &logical_dir)?;
        if !directory.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!(
                    "missing retained content directory: {}",
                    directory.display()
                ),
            ));
        }
        let individual = match stream_name.as_str() {
            "import.google_keep" | "import.mem" => item.get("body"),
            "import.old_blogs" => item.get("blog_text"),
            "import.facebook" | "import.instagram" | "import.linkedin" => item.get("social_text"),
            _ => None,
        };
        if let Some(body) = individual.and_then(Value::as_str) {
            let name = if item.get("social_text").is_some() {
                solstone_core_import_sources::facebook::PASSAGE
            } else {
                "note_transcript.md"
            };
            let transcript = contained_file(root, &directory.join(name))?;
            if transcript.is_file() {
                content.push(json!({"type":"markdown","content":body}));
            }
            continue;
        }
        let transcript = directory.join("conversation_transcript.jsonl");
        if transcript.exists() {
            let transcript = contained_file(root, &transcript)?;
            let text = fs::read_to_string(transcript)?;
            for line in text.lines().skip(1).filter(|line| !line.trim().is_empty()) {
                content.push(serde_json::from_str(line).map_err(std::io::Error::other)?);
            }
        }
        let mut markdown = fs::read_dir(&directory)?.collect::<Result<Vec<_>, _>>()?;
        markdown.sort_by_key(|entry| entry.file_name());
        for entry in markdown {
            if entry
                .file_name()
                .to_string_lossy()
                .ends_with("_transcript.md")
            {
                let path = contained_file(root, &entry.path())?;
                let logical_path = logical_dir.join(entry.file_name());
                let raw = fs::read_to_string(&path)?;
                let projected = solstone_core_format::stored_markdown::project_file(
                    root,
                    &logical_path,
                    raw.trim(),
                    locale,
                    None,
                );
                content.push(json!({"type": "markdown", "content": projected.unwrap_or(raw)}));
            }
        }
    }
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn old_blogs_detail_shows_only_the_selected_post_in_a_shared_window() {
        let root = tempdir().unwrap();
        let dir = root
            .path()
            .join("chronicle/20060402/import.old_blogs/120000_300");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("note_transcript.md"), "first post and second post").unwrap();
        let item = json!({"blog_text":"first post","segments":[
            {"day":"20060402","stream":"import.old_blogs","key":"120000_300"}
        ]});
        assert_eq!(
            read_item_content(root.path(), "google_takeout", &item, ENGLISH).unwrap(),
            vec![json!({"type":"markdown","content":"first post"})]
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn native_and_canonical_content_paths_read_exact_bytes_and_refuse_outside_paths() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("journal");
        fs::create_dir(&root).unwrap();
        #[cfg(windows)]
        let root = PathBuf::from(
            root.canonicalize()
                .unwrap()
                .to_str()
                .unwrap()
                .strip_prefix(r"\\?\")
                .unwrap(),
        );
        let relative = Path::new("chronicle")
            .join("20260101")
            .join("import.chatgpt")
            .join("090000_300");
        let directory = root.join(&relative);
        fs::create_dir_all(&directory).unwrap();
        let transcript = directory.join("conversation_transcript.jsonl");
        fs::write(
            &transcript,
            "{}\n{\"speaker\":\"You\",\"text\":\"inside transcript\"}\n",
        )
        .unwrap();
        fs::write(directory.join("note_transcript.md"), "inside markdown").unwrap();
        let canonical = transcript.canonicalize().unwrap();
        #[cfg(windows)]
        assert!(
            canonical.strip_prefix(&root).is_err(),
            "fixture must force the canonical-root fallback"
        );
        for path in [
            &transcript,
            &canonical,
            &relative.join("conversation_transcript.jsonl"),
        ] {
            let resolved = contained_file(&root, path).unwrap();
            assert_eq!(fs::read(resolved).unwrap(), fs::read(&transcript).unwrap());
        }
        let item = json!({"segments":[{"day":"20260101","key":"090000_300"}]});
        assert_eq!(
            read_item_content(&root, "chatgpt", &item, ENGLISH).unwrap(),
            vec![
                json!({"speaker":"You","text":"inside transcript"}),
                json!({"type":"markdown","content":"inside markdown"})
            ]
        );
        let outside = temporary.path().join("outside.jsonl");
        fs::write(&outside, "{}\n{\"text\":\"outside marker\"}\n").unwrap();
        assert!(contained_file(&root, &outside).is_err());
        assert!(
            contained_file(
                &root,
                &root.join("chronicle").join("..").join("outside.jsonl")
            )
            .is_err()
        );
        #[cfg(unix)]
        {
            // POSIX symlink fixture; Windows' lexical/canonical cases remain above.
            fs::remove_file(&transcript).unwrap();
            std::os::unix::fs::symlink(&outside, &transcript).unwrap();
            assert!(read_item_content(&root, "chatgpt", &item, ENGLISH).is_err());
            assert!(
                fs::read_to_string(&outside)
                    .unwrap()
                    .contains("outside marker")
            );
        }
    }

    #[cfg(feature = "full-tests")]
    fn seed_legacy_source_rows(root: &Path) -> PathBuf {
        let directory = root.join("imports").join("20260101_120000");
        fs::create_dir_all(&directory).unwrap();
        let mut rows = Vec::new();
        for (id, key) in [("active", "090000_300"), ("deleted", "100000_300")] {
            let segment = root
                .join("chronicle")
                .join("20260101")
                .join("import.chatgpt")
                .join(key);
            fs::create_dir_all(&segment).unwrap();
            if id == "deleted" {
                fs::write(segment.join("tombstone.json"), b"{}").unwrap();
            }
            rows.push(json!({"id":id,"title":format!("title {id}"),"preview":format!("preview {id}"),"segments":[{"day":"20260101","key":key}]}).to_string());
        }
        fs::write(
            directory.join("content_manifest.jsonl"),
            rows.join("\n") + "\n",
        )
        .unwrap();
        directory
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn contained_source_precedence_and_optional_fallback_keep_deleted_legacy_rows_hidden() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        let directory = seed_legacy_source_rows(root);
        fs::write(
            directory.join("imported.json"),
            r#"{"source_type":"chatgpt"}"#,
        )
        .unwrap();
        fs::write(directory.join("import.json"), r#"{"source":"audio"}"#).unwrap();
        let check = || {
            assert_eq!(source_type(root, &directory).unwrap(), "chatgpt");
            let (_, rows) = content_manifest(root, "20260101_120000").unwrap();
            assert_eq!(
                rows.iter()
                    .map(|row| row["id"].as_str().unwrap())
                    .collect::<Vec<_>>(),
                ["active"]
            );
        };
        check();
        fs::write(directory.join("import.json"), r#"{"source":"chatgpt"}"#).unwrap();
        fs::remove_file(directory.join("imported.json")).unwrap();
        check();
        fs::write(directory.join("imported.json"), b"{").unwrap();
        check();
    }

    #[cfg(all(unix, feature = "full-tests"))]
    async fn assert_metadata_refusal(response: Response) {
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["reason_code"], "import_metadata_failed");
        let text = std::str::from_utf8(&body).unwrap();
        for marker in ["outside marker", "title deleted", "preview deleted"] {
            assert!(!text.contains(marker), "{text}");
        }
    }

    // POSIX external-leaf fixture; portable content and deletion controls stay active.
    #[cfg(all(unix, feature = "full-tests"))]
    #[tokio::test]
    async fn refused_metadata_is_an_error_and_cannot_expose_deleted_or_external_content() {
        let temporary = tempdir().unwrap();
        let root = temporary.path().join("journal");
        let directory = seed_legacy_source_rows(&root);
        let outside = temporary.path().join("external.json");
        fs::write(&outside, r#"{"source_type":"chatgpt","importer":"image","segments":[{"day":"20260101","segment":"090000_300"}],"marker":"outside marker"}"#).unwrap();
        std::os::unix::fs::symlink(&outside, directory.join("imported.json")).unwrap();
        let state = AppState {
            root: root.clone(),
            route: None,
        };
        assert_metadata_refusal(
            list(
                State(state.clone()),
                AxumPath("20260101_120000".into()),
                Query(HashMap::new()),
                None,
            )
            .await,
        )
        .await;
        assert_metadata_refusal(
            detail(
                State(state.clone()),
                AxumPath(("20260101_120000".into(), "deleted".into())),
                None,
            )
            .await,
        )
        .await;
        assert!(source_type(&root, &directory).is_err());
        assert!(image_content_items(&root, &directory).is_err());
        assert!(audio_content_items(&root, &directory).is_err());
        fs::remove_file(directory.join("content_manifest.jsonl")).unwrap();
        for source in ["image", "audio"] {
            fs::write(
                directory.join("import.json"),
                json!({"source":source}).to_string(),
            )
            .unwrap();
            assert_metadata_refusal(
                list(
                    State(state.clone()),
                    AxumPath("20260101_120000".into()),
                    Query(HashMap::new()),
                    None,
                )
                .await,
            )
            .await;
        }
        assert!(
            fs::read_to_string(outside)
                .unwrap()
                .contains("outside marker")
        );
    }

    #[test]
    fn rebuilt_conversation_previews_use_the_owner_message() {
        for owner_label in ["You", "Human"] {
            let temp = tempdir().unwrap();
            let root = temp.path();
            let timestamp = "20260101_120000";
            let import_dir = root.join("imports").join(timestamp);
            fs::create_dir_all(&import_dir).unwrap();
            let file_path = root
                .join("chronicle/20260101/import.chatgpt/120000_300/conversation_transcript.jsonl");
            fs::create_dir_all(file_path.parent().unwrap()).unwrap();
            let transcript = [
                json!({"imported": {"id": timestamp}}),
                json!({"start": "00:00:00", "speaker": "Assistant", "text": "assistant reply"}),
                json!({"start": "00:01:00", "speaker": "Unknown", "text": "unassigned message"}),
                json!({"start": "00:02:00", "speaker": owner_label, "text": "owner request"}),
            ]
            .map(|row| row.to_string())
            .join("\n");
            fs::write(&file_path, transcript).unwrap();
            fs::write(
                import_dir.join("imported.json"),
                json!({
                    "source_type": "chatgpt",
                    "all_created_files": [file_path.to_str().unwrap()]
                })
                .to_string(),
            )
            .unwrap();

            let items = derive_content_items(root, timestamp).unwrap().unwrap();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0]["preview"], "owner request");
            assert_eq!(items[0]["title"], "owner request");
            assert_eq!(items[0]["meta"]["message_count"], 3);
        }
    }

    #[test]
    fn test_derive_content_items_fails_on_missing_created_file() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        let timestamp = "20260101_120000";
        let import_dir = root.join("imports").join(timestamp);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("imported.json"),
            json!({
                "source_type": "chatgpt",
                "all_created_files": ["/chronicle/20260101/import.chatgpt/convo/item.jsonl"]
            })
            .to_string(),
        )
        .unwrap();
        let result = derive_content_items(root, timestamp);
        assert!(result.is_err(), "missing created file should fail closed");
    }

    #[test]
    fn test_derive_content_items_fails_on_corrupt_created_file() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        let timestamp = "20260101_120000";
        let import_dir = root.join("imports").join(timestamp);
        fs::create_dir_all(&import_dir).unwrap();
        let file_path = root.join("chronicle/20260101/import.chatgpt/convo/item.jsonl");
        fs::create_dir_all(file_path.parent().unwrap()).unwrap();
        fs::write(&file_path, "not valid json lines\n").unwrap();
        fs::write(
            import_dir.join("imported.json"),
            json!({
                "source_type": "chatgpt",
                "all_created_files": [file_path.to_str().unwrap()]
            })
            .to_string(),
        )
        .unwrap();
        let result = derive_content_items(root, timestamp);
        assert!(result.is_err(), "corrupt jsonl should fail closed");
    }

    #[test]
    fn a_corrupt_message_line_after_a_valid_header_also_fails_closed() {
        // The previous test is corrupt on its first line; this one is corrupt only in the
        // message lines after a valid header, which is where a lenient parser hides it.
        let temp = tempdir().unwrap();
        let root = temp.path();
        let timestamp = "20260101_120001";
        let import_dir = root.join("imports").join(timestamp);
        fs::create_dir_all(&import_dir).unwrap();
        let file_path = root.join("chronicle/20260101/import.chatgpt/convo/item.jsonl");
        fs::create_dir_all(file_path.parent().unwrap()).unwrap();
        fs::write(
            &file_path,
            "{\"imported\":{\"id\":\"x\"}}\n{\"role\":\"user\",\"text\":\"kept\"}\n{ not json\n",
        )
        .unwrap();
        fs::write(
            import_dir.join("imported.json"),
            json!({
                "source_type": "chatgpt",
                "all_created_files": [file_path.to_str().unwrap()]
            })
            .to_string(),
        )
        .unwrap();
        assert!(
            derive_content_items(root, timestamp).is_err(),
            "a corrupt message line must not be skipped"
        );
    }

    #[test]
    fn content_rows_naming_a_deleted_segment_are_left_off() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        let timestamp = "20260101_120000";
        let import_dir = root.join("imports").join(timestamp);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("imported.json"),
            json!({"source_type": "chatgpt"}).to_string(),
        )
        .unwrap();
        let stream_dir = root.join("chronicle/20260101/import.chatgpt");
        for key in ["090000_300", "100000_300", "110000_300", "120000_300"] {
            fs::create_dir_all(stream_dir.join(key)).unwrap();
        }
        let rows = [
            ("kept", vec!["090000_300"]),
            ("tombstoned", vec!["090000_300", "100000_300"]),
            ("mid-removal", vec!["110000_300"]),
            ("also-kept", vec!["120000_300"]),
        ];
        let manifest: String = rows
            .iter()
            .map(|(id, keys)| {
                let segments: Vec<Value> = keys
                    .iter()
                    .map(|key| json!({"day": "20260101", "key": key}))
                    .collect();
                format!(
                    "{}\n",
                    json!({"id": id, "title": format!("title {id}"), "preview": format!("preview {id}"), "segments": segments})
                )
            })
            .collect();
        fs::write(import_dir.join("content_manifest.jsonl"), manifest).unwrap();
        let ids = |root: &Path| -> Vec<String> {
            let (_, items) = content_manifest(root, timestamp).unwrap();
            items
                .iter()
                .map(|item| item["id"].as_str().unwrap().to_owned())
                .collect()
        };
        assert_eq!(
            ids(root),
            ["kept", "tombstoned", "mid-removal", "also-kept"]
        );

        fs::write(stream_dir.join("100000_300/tombstone.json"), b"{}").unwrap();
        fs::rename(
            stream_dir.join("110000_300"),
            stream_dir.join(".removing_110000_300"),
        )
        .unwrap();
        assert_eq!(ids(root), ["kept", "also-kept"]);
    }

    #[test]
    fn the_content_manifest_reader_refuses_a_corrupt_row_instead_of_dropping_it() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("content_manifest.jsonl");
        fs::write(&path, "{\"id\":\"a\"}\n{ not json\n{\"id\":\"c\"}\n").unwrap();
        let error = read_jsonl(&path).expect_err("a corrupt row must be an error");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        fs::write(&path, "{\"id\":\"a\"}\n\n{\"id\":\"c\"}\n").unwrap();
        assert_eq!(read_jsonl(&path).unwrap().len(), 2, "blank lines are fine");
    }

    #[test]
    fn imported_markdown_and_ics_manifest_display_project_for_non_english_locale() {
        use solstone_core_format::stored_markdown::{
            Document,
            imported::{Copy, EventRecurrence, RecurrenceFrequency, WeekdayToken},
        };

        let temp = tempdir().unwrap();
        let root = temp.path();
        let seg = root.join("chronicle/20260401/import.document/090000_300");
        fs::create_dir_all(&seg).unwrap();
        let mut doc = Document::plain("# Report\n\n".into());
        doc.push_imported(Copy::DocumentType);
        doc.push_str("\n");
        doc.push_imported(Copy::DocumentPages { count: 1 });
        doc.push_str("\n\n---\n\n");
        doc.push_imported(Copy::DocumentPageHeading { page: 1 });
        doc.push_str("\n\nHello owner.\n");
        let transcript_path = seg.join("document_transcript.md");
        fs::write(&transcript_path, doc.as_bytes()).unwrap();
        doc.save_display_receipt_private(&transcript_path).unwrap();

        let item =
            json!({"segments":[{"day":"20260401","key":"090000_300","stream":"import.document"}]});
        let locale = solstone_core_convey_http::window_catalog::packaged_locale(Some("en-XA"));
        let english = read_item_content(root, "document", &item, ENGLISH).unwrap();
        let localized = read_item_content(root, "document", &item, locale).unwrap();
        assert_eq!(english[0]["content"].as_str().unwrap(), &*doc);
        if locale == ENGLISH {
            assert_eq!(localized[0]["content"], english[0]["content"]);
        } else {
            assert_ne!(localized[0]["content"], english[0]["content"]);
            assert!(
                localized[0]["content"]
                    .as_str()
                    .unwrap()
                    .contains("Hello owner.")
            );
        }

        let recurrence: EventRecurrence = EventRecurrence {
            frequency: RecurrenceFrequency::Weekly,
            interval: 1,
            by_day: vec![WeekdayToken::Mon],
            by_nth_day: Vec::new(),
            by_month_day: None,
            by_month: Vec::new(),
            count: Some(1),
            until: None,
        };
        let mut manifest_item = json!({
            "id": "event-0",
            "title": "Standup",
            "date": "20260401",
            "type": "event",
            "preview": "all day · weekly on Mon, 1 time",
            "meta": { "recurrence": "weekly on Mon, 1 time" },
            "display": {
                "all_day_days": 1,
                "recurrence": recurrence,
                "preview_from_meta": true
            }
        });
        let mut en_item = manifest_item.clone();
        project_manifest_item(&mut en_item, ENGLISH);
        assert!(en_item.get("display").is_none());
        assert_eq!(en_item["preview"], "all day · weekly on Mon, 1 time");

        project_manifest_item(&mut manifest_item, locale);
        assert!(manifest_item.get("display").is_none());
        if locale != ENGLISH {
            assert_ne!(manifest_item["meta"]["recurrence"], "weekly on Mon, 1 time");
            assert_ne!(manifest_item["preview"], "all day · weekly on Mon, 1 time");
        }
    }

    #[test]
    fn an_events_stored_time_is_on_the_readers_clock() {
        const RANGE: &str = "2:00 PM–3:15 PM";
        // A one-off event has nothing else to translate, so it carries no display.
        for display in [None, Some(json!({"preview_from_meta": true}))] {
            let mut item = json!({
                "id": "event-0", "title": "Lunch at 1:00 PM", "date": "20260401", "type": "event",
                "preview": format!("{RANGE} · Café at 2:00 PM"),
                "meta": { "time_range": RANGE, "location": "Café" },
            });
            if let Some(display) = display {
                item["display"] = display;
            }
            let mut english = item.clone();
            project_manifest_item(&mut english, ENGLISH);
            assert_eq!(english["meta"]["time_range"], RANGE);

            project_manifest_item(&mut item, "de");
            assert_eq!(item["meta"]["time_range"], "14:00–15:15");
            let preview = item["preview"].as_str().unwrap();
            assert!(preview.starts_with("14:00–15:15 · Café"), "{preview}");
            assert_eq!(item["title"], "Lunch at 1:00 PM");
        }
        let mut untimed = json!({"id": "n", "title": "Note", "preview": "call at 2:00 PM"});
        project_manifest_item(&mut untimed, "de");
        assert_eq!(untimed["preview"], "call at 2:00 PM");
    }

    #[test]
    fn timed_event_manifest_preview_localizes_attendees_and_keeps_raw_rule() {
        let dir = tempfile::tempdir().unwrap();
        let ics_path = dir.path().join("timed.ics");
        std::fs::write(
            &ics_path,
            "\
BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\n\
UID:evt-timed-multi\r\n\
DTSTART:20260401T140000Z\r\n\
DTEND:20260401T150000Z\r\n\
SUMMARY:Sync\r\n\
ATTENDEE;CN=Alice:mailto:alice@example.com\r\n\
ATTENDEE;CN=\"Doe, Jane\":mailto:jane@example.com\r\n\
ATTENDEE;CN=Bob:mailto:bob@example.com\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:evt-with-desc\r\n\
DTSTART:20260401T160000Z\r\n\
DTEND:20260401T170000Z\r\n\
SUMMARY:With Notes\r\n\
DESCRIPTION:Discuss Alice, Bob\r\n\
ATTENDEE;CN=Alice:mailto:alice@example.com\r\n\
ATTENDEE;CN=Bob:mailto:bob@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n",
        )
        .unwrap();
        let rendered =
            solstone_core_import_sources::ics::render(&ics_path, &jiff::tz::TimeZone::UTC).unwrap();
        let timed_item = rendered
            .items
            .iter()
            .find(|item| item["title"] == "Sync")
            .unwrap();
        for (locale, sep) in [("ja", "、"), ("zh-Hans", "、"), ("my", "၊ "), ("th", " ")] {
            let mut projected = timed_item.clone();
            project_manifest_item(&mut projected, locale);
            assert!(projected.get("display").is_none());
            let preview = projected["preview"].as_str().unwrap();
            let expected = format!("Alice{sep}Doe, Jane{sep}Bob");
            assert!(preview.contains(&expected), "{locale}: {preview}");
            assert!(
                !preview.contains("Alice, Doe") && !preview.contains("Jane, Bob"),
                "{locale}: {preview}"
            );
        }

        // Negative twin 1: non-empty owner description stays verbatim.
        let mut desc_item = rendered
            .items
            .iter()
            .find(|item| item["title"] == "With Notes")
            .unwrap()
            .clone();
        project_manifest_item(&mut desc_item, "ja");
        assert_eq!(desc_item["preview"], "Discuss Alice, Bob");

        // Negative twin 2: legacy manifest item without preview_from_meta keeps English preview.
        let mut legacy = json!({
            "id": "event-legacy",
            "title": "Legacy",
            "date": "20260401",
            "type": "event",
            "preview": "2:00 PM–3:00 PM · Alice, Doe, Jane, Bob",
            "meta": {
                "time_range": "2:00 PM–3:00 PM",
                "attendee_names": ["Alice", "Doe, Jane", "Bob"]
            }
        });
        project_manifest_item(&mut legacy, "ja");
        assert_eq!(legacy["preview"], "14:00–15:00 · Alice, Doe, Jane, Bob");

        // Direct unit fixture: raw meta.recurrence survives when display.recurrence is absent/unrecognized.
        for bad_recurrence in [None, Some(json!({"frequency": "unknown_future"}))] {
            let mut display = serde_json::Map::new();
            display.insert("preview_from_meta".to_owned(), json!(true));
            if let Some(value) = bad_recurrence {
                display.insert("recurrence".to_owned(), value);
            }
            let mut item = json!({
                "id": "event-raw-rrule",
                "title": "Raw Rule",
                "date": "20260401",
                "type": "event",
                "preview": "2:00 PM–3:00 PM · Alice, Bob · FREQ=CUSTOM",
                "meta": {
                    "time_range": "2:00 PM–3:00 PM",
                    "attendee_names": ["Alice", "Bob"],
                    "recurrence": "FREQ=CUSTOM"
                },
                "display": display
            });
            project_manifest_item(&mut item, "ja");
            assert_eq!(item["preview"], "14:00–15:00 · Alice、Bob · FREQ=CUSTOM");
        }
    }

    #[test]
    fn fallback_titles_project_for_non_english_locale_and_strip_display_metadata() {
        let locale = solstone_core_convey_http::window_catalog::packaged_locale(Some("en-XA"));
        let cases = [
            (
                "Conversation 3",
                json!({"title_fallback": "conversation_numbered", "number": 3}),
            ),
            (
                "Activity 7",
                json!({"title_fallback": "activity_numbered", "number": 7}),
            ),
            (
                "Conversation segment",
                json!({"title_fallback": "conversation_segment"}),
            ),
            ("Image import", json!({"title_fallback": "image"})),
            ("Audio import", json!({"title_fallback": "audio"})),
            (
                "Untitled event",
                json!({"title_fallback": "event_untitled"}),
            ),
        ];
        for (english_title, display) in cases {
            let mut en_item = json!({"id": "x", "title": english_title, "display": display});
            project_manifest_item(&mut en_item, ENGLISH);
            assert!(en_item.get("display").is_none());
            assert_eq!(en_item["title"], english_title);

            let mut loc_item = json!({"id": "x", "title": english_title, "display": display});
            project_manifest_item(&mut loc_item, locale);
            assert!(loc_item.get("display").is_none());
            if locale == ENGLISH {
                assert_eq!(loc_item["title"], english_title);
            } else {
                assert_ne!(loc_item["title"], english_title);
            }
        }
    }
}
