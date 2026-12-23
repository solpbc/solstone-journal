// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    collections::{BTreeSet, HashMap},
    fs,
    io::{BufRead, BufReader},
    path::Path,
    sync::LazyLock,
};

use axum::{
    extract::{Path as AxumPath, Query, State},
    http::StatusCode,
    response::Response,
};
use serde_json::{Map, Value, json};

use axum::Extension;
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{ENGLISH, response_locale, text},
};
use solstone_core_import::held;

use crate::{
    AppState,
    http::{import_not_found, json as json_response},
};

#[derive(Clone, Copy)]
struct SourceMetadata {
    name: &'static str,
    display_name: &'static str,
    icon: &'static str,
    catalog_icon: &'static str,
    description: &'static str,
    input_type: &'static str,
    upload_prompt: &'static str,
    has_guide: bool,
    accept: &'static str,
    scope_label: &'static str,
    categories: &'static [&'static str],
    synonyms: &'static [&'static str],
    family: &'static [&'static str],
    popular: bool,
    heavy_desktop: bool,
    generic_catchall: bool,
    catalog_rank: u8,
}

const CATALOG_CATEGORIES: &[(&str, &str)] = &[
    ("popular", "journal.window.sources.catalog.category.popular"),
    (
        "journals",
        "journal.window.sources.catalog.category.journals",
    ),
    (
        "ai_chats",
        "journal.window.sources.catalog.category.ai.chats",
    ),
    ("notes", "journal.window.sources.catalog.category.notes"),
    ("fitness", "journal.window.sources.catalog.category.fitness"),
    ("blogs", "journal.window.sources.catalog.category.blogs"),
    (
        "calendar_audio",
        "journal.window.sources.catalog.category.calendar.audio",
    ),
    ("all", "journal.window.sources.catalog.category.all"),
];

const SOURCES: &[SourceMetadata] = &[
    SourceMetadata {
        name: "ics",
        display_name: "journal.window.import.source.ics.name",
        icon: "calendar",
        catalog_icon: "calendar",
        description: "journal.window.import.source.ics.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.ics.upload.prompt",
        has_guide: true,
        accept: ".ics,.zip",
        scope_label: "journal.window.import.scope.calendar.file",
        categories: &["calendar_audio"],
        synonyms: &[
            "calendar",
            "ical",
            "ics",
            "google calendar",
            "apple calendar",
            "outlook",
            "events",
        ],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 12,
    },
    SourceMetadata {
        name: "chatgpt",
        display_name: "journal.window.import.source.chatgpt.name",
        icon: "message-square",
        catalog_icon: "message-square",
        description: "journal.window.import.source.chatgpt.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.chatgpt.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["popular", "ai_chats"],
        synonyms: &["openai", "gpt", "ai", "chats", "conversations", "json"],
        family: &[],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 2,
    },
    SourceMetadata {
        name: "claude",
        display_name: "journal.window.import.source.claude.name",
        icon: "message-circle",
        catalog_icon: "message-circle",
        description: "journal.window.import.source.claude.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.claude.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["popular", "ai_chats"],
        synonyms: &["anthropic", "ai", "chats", "conversations", "json"],
        family: &[],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 3,
    },
    SourceMetadata {
        name: "gemini",
        display_name: "journal.window.import.source.gemini.name",
        icon: "sparkles",
        catalog_icon: "sparkles",
        description: "journal.window.import.source.gemini.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.gemini.upload.prompt",
        has_guide: true,
        accept: ".zip,.json",
        scope_label: "journal.window.import.scope.export.zip.json",
        categories: &["ai_chats"],
        synonyms: &["google", "bard", "ai", "chats", "takeout", "json"],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 10,
    },
    SourceMetadata {
        name: "journal_archive",
        display_name: "journal.window.import.source.journal.archive.name",
        icon: "book",
        catalog_icon: "book",
        description: "journal.window.import.source.journal.archive.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.journal.archive.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["journals"],
        synonyms: &["solstone", "journal", "backup", "merge", "zip"],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 13,
    },
    SourceMetadata {
        name: "audio_archive",
        display_name: "journal.window.import.source.audio.archive.name",
        icon: "archive",
        catalog_icon: "archive",
        description: "journal.window.import.source.audio.archive.description",
        input_type: "path_input",
        upload_prompt: "journal.window.import.source.audio.archive.upload.prompt",
        has_guide: false,
        accept: "",
        scope_label: "journal.window.import.scope.local.folder",
        categories: &["calendar_audio"],
        synonyms: &[
            "voice",
            "audio",
            "recordings",
            "memos",
            "folder",
            "mp3",
            "m4a",
            "wav",
        ],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 14,
    },
    SourceMetadata {
        name: "recording",
        display_name: "journal.window.import.source.recording.name",
        icon: "mic",
        catalog_icon: "mic",
        description: "journal.window.import.source.recording.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.recording.upload.prompt",
        has_guide: false,
        accept: ".flac,.gif,.jpeg,.jpg,.m4a,.mov,.mp3,.mp4,.ogg,.opus,.png,.wav,.webm,.webp",
        scope_label: "journal.window.import.scope.audio.video",
        categories: &[],
        synonyms: &[
            "audio", "video", "voice", "memo", "mp3", "m4a", "wav", "mp4", "mov",
        ],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: true,
        catalog_rank: 90,
    },
    SourceMetadata {
        name: "document",
        display_name: "journal.window.import.source.document.name",
        icon: "file",
        catalog_icon: "file",
        description: "journal.window.import.source.document.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.document.upload.prompt",
        has_guide: false,
        accept: ".pdf,.docx,.docm,.xlsx,.xlsm,.xlsb,.pptx,.pptm,.ppsx,.doc,.xls,.ppt,.epub,.odt,.ods,.odp,.rtf,.eml,.csv,.tsv,.html,.htm",
        scope_label: "journal.window.import.scope.document.file",
        categories: &[],
        synonyms: &[
            "pdf",
            "word",
            "docx",
            "spreadsheet",
            "xlsx",
            "epub",
            "rtf",
            "html",
            "csv",
        ],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: true,
        catalog_rank: 91,
    },
    SourceMetadata {
        name: "image",
        display_name: "journal.window.import.source.image.name",
        icon: "image",
        catalog_icon: "image",
        description: "journal.window.import.source.image.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.image.upload.prompt",
        has_guide: false,
        accept: ".png,.jpg,.jpeg,.webp,.gif",
        scope_label: "journal.window.import.scope.image.file",
        categories: &[],
        synonyms: &[
            "photo",
            "picture",
            "png",
            "jpg",
            "jpeg",
            "webp",
            "screenshot",
        ],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: true,
        catalog_rank: 92,
    },
    SourceMetadata {
        name: "strava",
        display_name: "journal.window.import.source.strava.name",
        icon: "activity",
        catalog_icon: "activity",
        description: "journal.window.import.source.strava.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.strava.upload.prompt",
        has_guide: true,
        accept: ".zip,.csv",
        scope_label: "journal.window.import.scope.export.zip.csv",
        categories: &["popular", "fitness"],
        synonyms: &[
            "workouts", "running", "cycling", "rides", "runs", "gpx", "fit", "csv",
        ],
        family: &[],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 6,
    },
    SourceMetadata {
        name: "apple_health",
        display_name: "journal.window.import.source.apple.health.name",
        icon: "heart-pulse",
        catalog_icon: "heart-pulse",
        description: "journal.window.import.source.apple.health.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.apple.health.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.desktop.export.zip",
        categories: &["popular", "fitness"],
        synonyms: &[
            "body",
            "workouts",
            "steps",
            "sleep",
            "heart rate",
            "iphone",
            "watch",
            "xml",
        ],
        family: &[],
        popular: true,
        heavy_desktop: true,
        generic_catchall: false,
        catalog_rank: 7,
    },
    SourceMetadata {
        name: "evernote",
        display_name: "journal.window.import.source.evernote.name",
        icon: "file",
        catalog_icon: "file",
        description: "journal.window.import.source.evernote.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.evernote.upload.prompt",
        has_guide: false,
        accept: ".enex",
        scope_label: "journal.window.import.scope.notebook.file",
        categories: &["notes"],
        synonyms: &["notes", "enex", "notebooks", "clippings"],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 11,
    },
    SourceMetadata {
        name: "google_takeout",
        display_name: "journal.window.import.keep.name",
        icon: "book-open",
        catalog_icon: "book-open",
        description: "journal.window.import.keep.description",
        input_type: "file",
        upload_prompt: "journal.window.import.keep.pick",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["popular", "notes", "blogs"],
        synonyms: &["google", "keep", "blogger", "takeout", "notes", "zip"],
        family: &["Google Keep", "Blogger"],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 4,
    },
    SourceMetadata {
        name: "apple_journal",
        display_name: "journal.window.import.source.apple.journal.name",
        icon: "book-open",
        catalog_icon: "book-open",
        description: "journal.window.import.source.apple.journal.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.apple.journal.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["journals"],
        synonyms: &["apple", "diary", "journal", "iphone", "html", "zip"],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 8,
    },
    SourceMetadata {
        name: "daylio",
        display_name: "journal.window.import.source.daylio.name",
        icon: "book-open",
        catalog_icon: "book-open",
        description: "journal.window.import.source.daylio.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.daylio.choose",
        has_guide: true,
        accept: ".csv",
        scope_label: "journal.window.import.scope.export.csv",
        categories: &["journals"],
        synonyms: &["mood", "diary", "journal", "tracker", "csv"],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 9,
    },
    SourceMetadata {
        name: "day_one",
        display_name: "journal.window.import.source.day.one.name",
        icon: "book-open",
        catalog_icon: "book-open",
        description: "journal.window.import.source.day.one.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.day.one.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["popular", "journals"],
        synonyms: &["diary", "journal", "json", "zip"],
        family: &[],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 1,
    },
    SourceMetadata {
        name: "facebook",
        display_name: "journal.window.import.source.facebook.name",
        icon: "book-open",
        catalog_icon: "book-open",
        description: if held::MESSENGER {
            "journal.window.import.source.facebook.description.posts"
        } else {
            "journal.window.import.source.facebook.description"
        },
        input_type: "file",
        upload_prompt: "journal.window.import.source.facebook.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["popular", "journals"],
        synonyms: if held::MESSENGER {
            &["facebook", "meta", "posts", "comments", "social", "zip"]
        } else {
            &[
                "facebook",
                "meta",
                "messenger",
                "posts",
                "comments",
                "chats",
                "social",
                "zip",
            ]
        },
        family: &[],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 5,
    },
    SourceMetadata {
        name: "linkedin",
        display_name: "journal.window.import.source.linkedin.name",
        icon: "book-open",
        catalog_icon: "book-open",
        description: "journal.window.import.source.linkedin.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.linkedin.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["popular", "journals"],
        synonyms: &[
            "linkedin",
            "posts",
            "connections",
            "messages",
            "chats",
            "career",
            "social",
            "zip",
        ],
        family: &[],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 6,
    },
    SourceMetadata {
        name: "mem",
        display_name: "journal.window.import.source.mem.name",
        icon: "book-open",
        catalog_icon: "book-open",
        description: "journal.window.import.source.mem.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.mem.upload.prompt",
        has_guide: true,
        accept: ".zip",
        scope_label: "journal.window.import.scope.export.zip",
        categories: &["popular", "notes"],
        synonyms: &["mem", "mem.ai", "notes", "meetings", "zip"],
        family: &[],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 7,
    },
    SourceMetadata {
        name: "old_blogs",
        display_name: "journal.window.import.source.blog.name",
        icon: "book-open",
        catalog_icon: "rss",
        description: "journal.window.import.source.blog.description",
        input_type: "file",
        upload_prompt: "journal.window.import.source.blog.upload.prompt",
        has_guide: false,
        accept: ".xml,.atom,.csv,.zip",
        scope_label: "journal.window.import.scope.blog.export",
        categories: &["popular", "blogs", "journals"],
        synonyms: &[
            "wordpress",
            "wxr",
            "blogger",
            "tumblr",
            "livejournal",
            "dreamwidth",
            "blog",
            "xml",
            "atom",
            "csv",
        ],
        family: &[
            "WordPress",
            "Blogger",
            "Tumblr",
            "LiveJournal",
            "Dreamwidth",
        ],
        popular: true,
        heavy_desktop: false,
        generic_catchall: false,
        catalog_rank: 5,
    },
    SourceMetadata {
        name: "quick",
        display_name: "journal.window.import.source.quick.name",
        icon: "zap",
        catalog_icon: "zap",
        description: "journal.window.import.source.quick.description",
        input_type: "text",
        upload_prompt: "journal.window.import.source.quick.upload.prompt",
        has_guide: false,
        accept: "",
        scope_label: "journal.window.import.scope.paste.text",
        categories: &[],
        synonyms: &["paste", "text", "note", "quick"],
        family: &[],
        popular: false,
        heavy_desktop: false,
        generic_catchall: true,
        catalog_rank: 93,
    },
];

static ICONS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../solstone-core-convey-shell/assets/static/icons/lucide.json"
    ))
    .expect("embedded Lucide icons")
});

#[derive(Clone, Debug)]
pub(crate) struct ImportInfo {
    /// The sole time value read by list ordering and status timeout arithmetic.
    pub(crate) imported_at: f64,
    pub(crate) values: Map<String, Value>,
}

#[cfg(unix)]
fn ctime(path: &Path) -> std::io::Result<f64> {
    use std::os::unix::fs::MetadataExt;

    let metadata = path.metadata()?;
    Ok(metadata.ctime() as f64 + metadata.ctime_nsec() as f64 / 1_000_000_000.0)
}

#[cfg(windows)]
fn ctime(path: &Path) -> std::io::Result<f64> {
    let metadata = path.metadata()?;
    let timestamp = metadata.created().or_else(|_| metadata.modified())?;
    timestamp
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .map_err(std::io::Error::other)
}

fn object_from_file(path: &Path) -> Result<Map<String, Value>, ()> {
    let text = fs::read_to_string(path).map_err(|_| ())?;
    serde_json::from_str::<Value>(&text)
        .map_err(|_| ())?
        .as_object()
        .cloned()
        .ok_or(())
}

fn value_from_file(path: &Path) -> Result<Value, ()> {
    let text = fs::read_to_string(path).map_err(|_| ())?;
    serde_json::from_str(&text).map_err(|_| ())
}

fn duration_minutes(files: &Value) -> Option<i64> {
    let mut times: Vec<&str> = files
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .filter_map(|path| Path::new(path).file_name().and_then(|name| name.to_str()))
        .filter(|name| {
            name.get(..6)
                .is_some_and(|time| time.bytes().all(|byte| byte.is_ascii_digit()))
        })
        .map(|name| &name[..6])
        .collect();
    times.sort_unstable();
    let (first, last) = (times.first()?, times.last()?);
    let minutes = |time: &str| -> i64 {
        time[..2].parse::<i64>().expect("digit-only hour") * 60
            + time[2..4].parse::<i64>().expect("digit-only minute")
    };
    let duration = minutes(last) - minutes(first);
    (duration > 0).then_some(duration)
}

fn localize_projected_error(locale: &str, message: &str) -> String {
    let locale = solstone_core_convey_http::window_catalog::packaged_locale(Some(locale));
    if locale == ENGLISH {
        return message.to_owned();
    }
    let key = match message {
        solstone_core_import::metadata::IMPORT_FAILED_REASON => {
            "journal.window.import.status.error.failed"
        }
        solstone_core_import::metadata::IMPORT_UNCONFIRMED_REASON => {
            "journal.window.import.status.error.unconfirmed"
        }
        "import status unavailable" => "journal.window.import.status.error.unavailable",
        "Import never completed" => "journal.window.import.status.error.never.completed",
        _ => return message.to_owned(),
    };
    text(locale, key)
}

#[cfg(test)]
pub(crate) fn load_import_info(root: &Path, timestamp: &str) -> Result<ImportInfo, std::io::Error> {
    load_import_info_for_locale(root, timestamp, ENGLISH)
}

pub(crate) fn load_import_info_for_locale(
    root: &Path,
    timestamp: &str,
    locale: &str,
) -> Result<ImportInfo, std::io::Error> {
    load_projected_import(root, timestamp, locale).map(|(info, _)| info)
}

/// The row an import reads as, and the projection it came from. The projection holds the whole
/// published record, so a page that also shows that record takes it from here: reading a large
/// one again costs most of a second.
fn load_projected_import(
    root: &Path,
    timestamp: &str,
    locale: &str,
) -> Result<(ImportInfo, solstone_core_import::ImportProjection), std::io::Error> {
    let directory = root.join("imports").join(timestamp);
    let created_at = ctime(&directory)?;
    let mut values = Map::new();
    values.insert("timestamp".into(), json!(timestamp));
    values.insert("created_at".into(), json!(created_at));
    values.insert("imported_at".into(), json!(created_at));
    let mut imported_at = created_at;
    // Reference parity: a malformed optional import.json is swallowed and contributes no ten fields.
    if let Ok(metadata) = object_from_file(&directory.join("import.json")) {
        if crate::audio_archive::selected(&metadata) {
            match crate::audio_archive::run_id(root, &metadata) {
                Ok(Some(id)) => {
                    values.insert("archive_run_id".into(), json!(id));
                }
                Ok(None) => (),
                Err(_) => {
                    values.insert("archive_lookup_unknown".into(), json!(true));
                }
            }
        }
        for key in [
            "original_filename",
            "file_size",
            "mime_type",
            "facet",
            "setting",
            "user_timestamp",
            "imported_via",
            "link_id",
            "observer_handle",
        ] {
            values.insert(
                key.into(),
                metadata.get(key).cloned().unwrap_or(Value::Null),
            );
        }
        if crate::bulk::requires_review(&metadata) {
            let phase = if metadata
                .get("preview")
                .is_some_and(|p| p["token"].is_string())
            {
                "ready"
            } else if metadata.contains_key("bulk_check_error") {
                "failed"
            } else {
                "checking"
            };
            values.insert("bulk_review_state".into(), json!(phase));
        }
        if let Some(hint) = metadata.get("source_hint").filter(|hint| hint.is_string()) {
            values.insert("source_hint".into(), hint.clone());
        }
        values.insert(
            "task_id".into(),
            metadata.get("task_id").cloned().unwrap_or(Value::Null),
        );
        if let Some(upload) = metadata.get("upload_timestamp").and_then(Value::as_f64) {
            imported_at = upload / 1000.0;
            values.insert("imported_at".into(), json!(imported_at));
        }
    }
    values.insert("processed".into(), Value::Bool(false));
    values.insert("error".into(), Value::Null);
    values.insert("error_stage".into(), Value::Null);
    let proj = solstone_core_import::project_import_result(root, timestamp);
    if let Some(result) = proj.raw_publication.as_ref().and_then(Value::as_object) {
        values.insert("processed".into(), Value::Bool(true));
        for key in [
            "total_files_created",
            "target_day",
            "source_type",
            "source_display",
            "entries_written",
            "entities_seeded",
            "date_range",
        ] {
            let default = if key == "total_files_created" {
                json!(0)
            } else {
                Value::Null
            };
            values.insert(key.into(), result.get(key).cloned().unwrap_or(default));
        }
        if result.contains_key("error") {
            values.insert(
                "error".into(),
                result.get("error").cloned().unwrap_or(Value::Null),
            );
            values.insert(
                "error_stage".into(),
                result.get("error_stage").cloned().unwrap_or(Value::Null),
            );
        }
        if let Some(duration) = result.get("all_created_files").and_then(duration_minutes) {
            values.insert("duration_minutes".into(), json!(duration));
        }
    }
    values.insert("status".into(), json!(proj.status.as_str()));
    values.insert(
        "error".into(),
        proj.error.as_ref().map_or(Value::Null, |err| {
            json!(localize_projected_error(locale, err))
        }),
    );
    values.insert(
        "error_stage".into(),
        proj.error_stage
            .as_ref()
            .map_or(Value::Null, |stage| json!(stage)),
    );
    if let Ok(finish_raw) = std::fs::read_to_string(directory.join("finish.txt")) {
        let projected = if locale != ENGLISH {
            std::fs::read(
                directory.join(solstone_core_import_sources::evernote::copy::FINISH_DISPLAY_FILE),
            )
            .ok()
            .and_then(|bytes| {
                solstone_core_import_sources::evernote::copy::FinishDisplay::project_bytes(
                    locale,
                    &finish_raw,
                    &bytes,
                )
            })
        } else {
            None
        };
        let finish = projected.as_deref().unwrap_or(&finish_raw).trim();
        if !finish.is_empty() {
            values.insert("finish".into(), json!(finish));
        }
    }
    if values.get("source_type").is_none_or(Value::is_null) && source(&proj.source_type).is_some() {
        values.insert("source_type".into(), json!(proj.source_type));
        values.insert("source_display".into(), json!(proj.source_display));
    }
    // Imports the native producer wrote carry the projection's facts (counts, generation,
    // gaps); every other importer's row keeps exactly the shape it always had.
    if proj.is_native() {
        values.extend(proj.native_row_overlay());
        // A source_type with no upload tile (e.g. `audio`) has no SOURCES entry to name
        // it, so the row would otherwise carry no source_display at all. Fall back to the
        // projection's own computed display; a source_type with a tile keeps the tile's
        // own wording untouched.
        if values.get("source_display").is_none_or(Value::is_null)
            && source(&proj.source_type).is_none()
        {
            values.insert("source_display".into(), json!(proj.source_display));
        }
    }
    Ok((
        ImportInfo {
            imported_at,
            values,
        },
        proj,
    ))
}

/// Any source this journal can hold imports from, offered or not.
fn source(name: &str) -> Option<&'static SourceMetadata> {
    SOURCES.iter().find(|item| item.name == name)
}
/// The sources an owner can choose here.
fn offered(on_phone: bool) -> impl Iterator<Item = &'static SourceMetadata> {
    SOURCES.iter().filter(move |item| {
        !held::is_held(item.name) && !(on_phone && DESKTOP_ONLY.contains(&item.name))
    })
}
pub(crate) fn source_icon(name: &str) -> Option<String> {
    source(name).and_then(|item| ICONS.get(item.icon).cloned())
}
/// Sources with no upload tile that the Import page still names in its own words.
const UNTILED_SOURCE_NAMES: &[(&str, &str)] = &[
    (
        "text",
        "journal.window.import.import.source.names.text.text",
    ),
    (
        "apple_notes",
        "journal.window.import.source.apple.notes.name",
    ),
];

pub(crate) fn source_display_localized(locale: &str, name: &str) -> Option<String> {
    source(name)
        .map(|item| text(locale, item.display_name))
        .or_else(|| {
            UNTILED_SOURCE_NAMES
                .iter()
                .find(|(untiled, _)| *untiled == name)
                .map(|(_, key)| text(locale, key))
        })
}

/// The zone names an audio archive can be placed in, in byte order: every name
/// in the bundled time zone database, each of which the journal reads, except
/// `Factory`, which names no place.
fn time_zone_names() -> &'static [String] {
    static NAMES: LazyLock<Vec<String>> = LazyLock::new(|| {
        let mut names: Vec<String> = jiff::tz::TimeZoneDatabase::bundled()
            .available()
            .map(|name| name.as_str().to_owned())
            .filter(|name| name != "Factory")
            .collect();
        names.sort();
        names
    });
    &NAMES
}

/// Sources the journal on a phone doesn't take: an Apple Health export is
/// brought in by a journal on a computer.
const DESKTOP_ONLY: &[&str] = &["apple_health"];

pub(crate) fn is_file_source_slug(name: &str) -> bool {
    offered(false).any(|item| item.name == name && item.input_type == "file")
}

pub(crate) fn is_desktop_only_source(name: &str) -> bool {
    DESKTOP_ONLY.contains(&name)
}

/// Localized discovery catalog categories (`[{ slug, label }]`) shared by
/// `/app/import/api/sources` and `/app/sources/api/catalog`.
#[must_use]
pub fn catalog_categories(locale: &str) -> Vec<Value> {
    CATALOG_CATEGORIES
        .iter()
        .map(|(slug, key)| {
            json!({
                "slug": slug,
                "label": text(locale, key),
            })
        })
        .collect()
}

/// Localized brand-first importer catalog (`!generic_catchall`) for
/// `/app/sources/api/catalog`, sorted in curated discovery order and respecting
/// desktop-only capability gates.
#[must_use]
pub fn catalog_importers(locale: &str, on_phone: bool) -> Vec<Value> {
    let mut items: Vec<&SourceMetadata> = offered(on_phone)
        .filter(|item| !item.generic_catchall)
        .collect();
    items.sort_by_key(|item| item.catalog_rank);
    items
        .into_iter()
        .map(|item| {
            json!({
                "slug": item.name,
                "name": text(locale, item.display_name),
                "description": text(locale, item.description),
                "icon": item.catalog_icon,
                "scope_label": text(locale, item.scope_label),
                "categories": item.categories,
                "synonyms": item.synonyms,
                "family": item.family,
                "popular": item.popular,
                "heavy_desktop": item.heavy_desktop,
                "has_guide": item.has_guide,
                "accept": item.accept,
                "href": format!("/app/import/#guide/{}", item.name),
            })
        })
        .collect()
}

/// Read-only count of open non-expired uploads under `<journal>/imports/.uploads/`.
#[must_use]
pub fn active_uploads_count(root: &Path) -> usize {
    crate::uploads::list_active_upload_values(root).len()
}

pub(crate) async fn sources(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<AppState>,
) -> Response {
    let locale = response_locale(selected_locale);
    let on_phone = state.route.is_some();
    let items: Vec<Value> = offered(on_phone)
        .map(|item| {
            let mut value = json!({
                "name": item.name,
                "display_name": text(locale, item.display_name),
                "icon": item.icon,
                "description": text(locale, item.description),
                "input_type": item.input_type,
                "upload_prompt": text(locale, item.upload_prompt),
                "has_guide": item.has_guide,
                "accept": item.accept,
                "icon_svg": ICONS.get(item.icon),
                "scope_label": text(locale, item.scope_label),
                "categories": item.categories,
                "synonyms": item.synonyms,
                "family": item.family,
                "popular": item.popular,
                "heavy_desktop": item.heavy_desktop,
                "generic_catchall": item.generic_catchall,
                "catalog_rank": item.catalog_rank,
                "href": format!("/app/import/#guide/{}", item.name),
            });
            if item.name == "apple_health" {
                value["too_big_words"] = json!(
                    solstone_core_import_sources::body_status::too_big_to_upload_words_localized(
                        locale
                    )
                );
            }
            if item.name == "audio_archive" {
                value["time_zones"] = json!(time_zone_names());
            }
            value
        })
        .collect();
    let total = items.len();
    json_response(
        StatusCode::OK,
        json!({
            "items": items,
            "total": total,
            "categories": catalog_categories(locale),
            "resumable": {
                "threshold_bytes": crate::uploads::RESUMABLE_THRESHOLD_BYTES,
                "chunk_bytes": crate::uploads::RESUMABLE_CHUNK_BYTES,
                "max_file_bytes": crate::uploads::MAX_UPLOAD_FILE_BYTES,
            },
        }),
    )
}

pub(crate) async fn list(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<AppState>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let locale = response_locale(selected_locale);
    let filter = query
        .get("source")
        .filter(|value| !value.is_empty())
        .map(String::as_str);
    let client_item = query
        .get("client_item_id")
        .filter(|value| !value.is_empty());
    let only_needs_review = matches!(
        query.get("needs_review").map(String::as_str),
        Some("1" | "true")
    );
    let imports_dir = state.root.join("imports");
    crate::lifecycle::maybe_sweep_abandoned_uploads(&state.root);
    let active_uploads = crate::uploads::list_active_upload_values(&state.root);
    let Ok(entries) = fs::read_dir(&imports_dir) else {
        return json_response(
            StatusCode::OK,
            json!({"imports": [], "active_uploads": active_uploads, "source_options": [], "total": 0, "page": 1, "per_page": 25, "pages": 0, "total_entries_written": 0, "total_entities_seeded": 0}),
        );
    };
    let mut rows = Vec::new();
    let waiting = solstone_core_import::segment_trash::waiting_by_import(&state.root);
    let mut source_options = BTreeSet::new();
    let apple = crate::body_state::apple_imports(&state.root);
    let sync_made = solstone_core_import::sync_state::SyncMadeImports::read(&state.root);
    for entry in entries.flatten() {
        let timestamp = entry.file_name().to_string_lossy().into_owned();
        if timestamp.len() != 15 || timestamp.matches('_').count() != 1 || !entry.path().is_dir() {
            continue;
        }
        let Ok(mut info) = load_import_info_for_locale(&state.root, &timestamp, locale) else {
            continue;
        };
        // Keep the selected-source row for reference recovery, and show its
        // indexed run once in ordinary history after native admission.
        if client_item.is_none()
            && info
                .values
                .get("archive_run_id")
                .and_then(Value::as_str)
                .is_some()
        {
            continue;
        }
        // A sync's runs are not imports: Plaud's recordings and the audio
        // folder's files stay out of history, where they are set up instead.
        if client_item.is_none() && sync_made.contains(&state.root, &timestamp) {
            continue;
        }
        // An Apple Health row is named and read as one before anything below
        // looks at its kind.
        crate::body_state::overlay(locale, &state.root, &timestamp, &mut info.values, &apple);
        let source_type = info
            .values
            .get("source_type")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        if let Some(display) = source_type
            .as_deref()
            .and_then(|name| source_display_localized(locale, name))
        {
            info.values.insert("source_display".into(), json!(display));
        }
        if let Some(name) = source_type.as_ref().filter(|name| !name.is_empty()) {
            source_options.insert(name.clone());
        }
        if filter.is_none_or(|wanted| source_type.as_deref() == Some(wanted))
            && client_item.is_none_or(|wanted| {
                let Ok(metadata) = object_from_file(&entry.path().join("import.json")) else {
                    return false;
                };
                if metadata.get("client_item_id").and_then(Value::as_str) != Some(wanted) {
                    return false;
                }
                info.values.insert("client_item_id".into(), json!(wanted));
                true
            })
        {
            let status = info.values.get("status").and_then(Value::as_str);
            let deletable = !matches!(status, Some("running" | "pending"))
                && solstone_core_import::import_trash::deletes_here(
                    &solstone_core_import::import_trash::source_of(&state.root, &timestamp),
                );
            let needs_review = row_needs_review(&state, &entry.path(), &timestamp, status);
            if only_needs_review && !needs_review {
                continue;
            }
            info.values.insert("deletable".into(), json!(deletable));
            // Its segments waiting in the trash, which an erase now takes too;
            // only when there are any, so a row's fields are as they were.
            if let Some(count) = waiting.get(&timestamp).filter(|count| **count > 0) {
                info.values.insert("waiting".into(), json!(count));
            }
            if needs_review {
                info.values.insert("needs_review".into(), json!(true));
            }
            rows.push(info);
        }
    }
    rows.sort_by(|left, right| {
        right
            .imported_at
            .total_cmp(&left.imported_at)
            // Filesystems with coarse ctime resolution can create several seeded
            // import directories in one tick. Preserve their chronological name
            // order for that otherwise indistinguishable case.
            .then_with(|| {
                right.values["timestamp"]
                    .as_str()
                    .cmp(&left.values["timestamp"].as_str())
            })
    });
    let page = query
        .get("page")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = query
        .get("per_page")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(25)
        .clamp(1, 100);
    let total = rows.len();
    let total_entries_written: i64 = rows
        .iter()
        .map(|row| {
            row.values
                .get("entries_written")
                .and_then(Value::as_i64)
                .unwrap_or(0)
        })
        .sum();
    let total_entities_seeded: i64 = rows
        .iter()
        .map(|row| {
            row.values
                .get("entities_seeded")
                .and_then(Value::as_i64)
                .unwrap_or(0)
        })
        .sum();
    let page_rows: Vec<Value> = rows
        .into_iter()
        .skip((page - 1).saturating_mul(per_page))
        .take(per_page)
        .map(|row| Value::Object(row.values))
        .collect();
    json_response(
        StatusCode::OK,
        json!({"imports": page_rows, "active_uploads": active_uploads, "source_options": source_options, "total": total, "page": page, "per_page": per_page, "pages": if total == 0 { 0 } else { total.div_ceil(per_page) }, "total_entries_written": total_entries_written, "total_entities_seeded": total_entities_seeded}),
    )
}

fn row_needs_review(
    state: &AppState,
    directory: &Path,
    timestamp: &str,
    status: Option<&str>,
) -> bool {
    if status != Some("pending") {
        return false;
    }
    if state
        .route
        .as_ref()
        .is_some_and(|slot| slot.retains(timestamp))
    {
        return false;
    }
    if directory.join("imported.json").exists() {
        return false;
    }
    let Ok(metadata) = solstone_core_import::read_import_metadata(&state.root, timestamp) else {
        return false;
    };
    if metadata.get("is_local_path").and_then(Value::as_bool) == Some(true) {
        return false;
    }
    let hint = metadata
        .get("source_hint")
        .and_then(Value::as_str)
        .map(str::trim);
    if hint == Some("audio_archive") {
        return false;
    }
    let confirmation_source = hint == Some("apple_health")
        || metadata
            .get("confirmation_required")
            .and_then(Value::as_bool)
            == Some(true);
    if !confirmation_source {
        return false;
    }
    if solstone_core_import::saved_start::saved_start_state(&metadata, timestamp)
        != solstone_core_import::saved_start::SavedStartState::Eligible
    {
        return false;
    }
    let Some(file_path) = metadata.get("file_path").and_then(Value::as_str) else {
        return false;
    };
    if !Path::new(file_path).exists() {
        return false;
    }
    if crate::lifecycle::apple_card_already_ran(&state.root, timestamp, false) {
        return false;
    }
    let projection = solstone_core_import::project_import_result(&state.root, timestamp);
    projection.status == solstone_core_import::ProjectionStatus::Pending
        && projection.raw_publication.is_none()
}

/// Fast read-only count of staged confirmation-required imports waiting for
/// owner review. Short-circuits immediately when `imported.json` exists and
/// performs zero staging sweep mutations.
pub fn pending_review_count(root: &Path, route: Option<&crate::ImportRouteSlot>) -> usize {
    collect_pending_reviews(root, route, ENGLISH).0
}

/// Read-only summary of up to 3 staged confirmation-required imports waiting for
/// owner review, newest first, paired with the full waiting count.
pub fn pending_review_summaries(root: &Path, route: Option<&crate::ImportRouteSlot>) -> Vec<Value> {
    collect_pending_reviews(root, route, ENGLISH).1
}

/// Locale-aware read-only count and up to 3 staged confirmation-required import
/// summaries (`{ id, source, swept_after_hour }`).
pub fn pending_review_summaries_in(
    root: &Path,
    route: Option<&crate::ImportRouteSlot>,
    locale: &str,
) -> (usize, Vec<Value>) {
    collect_pending_reviews(root, route, locale)
}

/// Locale-aware read-only staged review entries for `/app/sources/api/catalog`.
///
/// Shares the exact eligibility rules of [`pending_review_summaries_in`] with
/// zero disk writes. `days` and `thoughts` are `null` while preview has not yet
/// completed (never fabricated as `0`).
#[must_use]
pub fn catalog_staged_reviews(
    root: &Path,
    route: Option<&crate::ImportRouteSlot>,
    locale: &str,
) -> Vec<Value> {
    collect_pending_review_entries(root, route, locale)
        .into_iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "source": entry.source_slug,
                "display_name": entry.display_name,
                "file_name": entry.file_name,
                "days": entry.days,
                "thoughts": entry.thoughts,
                "href": format!("/app/import/{}", entry.id),
            })
        })
        .collect()
}

struct PendingReviewEntry {
    id: String,
    source_slug: String,
    display_name: String,
    file_name: String,
    days: Option<u64>,
    thoughts: Option<u64>,
    swept_after_hour: bool,
}

fn collect_pending_reviews(
    root: &Path,
    route: Option<&crate::ImportRouteSlot>,
    locale: &str,
) -> (usize, Vec<Value>) {
    let entries = collect_pending_review_entries(root, route, locale);
    let count = entries.len();
    let summaries = entries
        .into_iter()
        .take(3)
        .map(|entry| {
            json!({
                "id": entry.id,
                "source": entry.display_name,
                "swept_after_hour": entry.swept_after_hour,
            })
        })
        .collect();
    (count, summaries)
}

fn collect_pending_review_entries(
    root: &Path,
    route: Option<&crate::ImportRouteSlot>,
    locale: &str,
) -> Vec<PendingReviewEntry> {
    let imports_dir = root.join("imports");
    let Ok(entries) = fs::read_dir(&imports_dir) else {
        return Vec::new();
    };
    let mut sync_made: Option<solstone_core_import::sync_state::SyncMadeImports> = None;
    let mut items: Vec<PendingReviewEntry> = Vec::new();
    for entry in entries.flatten() {
        let timestamp = entry.file_name().to_string_lossy().into_owned();
        if timestamp.len() != 15 || timestamp.matches('_').count() != 1 || !entry.path().is_dir() {
            continue;
        }
        let directory = entry.path();
        if directory.join("imported.json").exists() {
            continue;
        }
        if route.is_some_and(|slot| slot.retains(&timestamp)) {
            continue;
        }
        let Ok(metadata) = solstone_core_import::read_import_metadata(root, &timestamp) else {
            continue;
        };
        if metadata.get("is_local_path").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let hint = metadata
            .get("source_hint")
            .and_then(Value::as_str)
            .map(str::trim);
        if hint == Some("audio_archive") {
            continue;
        }
        let confirmation_source = hint == Some("apple_health")
            || metadata
                .get("confirmation_required")
                .and_then(Value::as_bool)
                == Some(true);
        if !confirmation_source {
            continue;
        }
        if crate::audio_archive::selected(&metadata)
            && matches!(crate::audio_archive::run_id(root, &metadata), Ok(Some(_)))
        {
            continue;
        }
        let sync = sync_made
            .get_or_insert_with(|| solstone_core_import::sync_state::SyncMadeImports::read(root));
        if sync.contains(root, &timestamp) {
            continue;
        }
        if solstone_core_import::saved_start::saved_start_state(&metadata, &timestamp)
            != solstone_core_import::saved_start::SavedStartState::Eligible
        {
            continue;
        }
        let Some(file_path) = metadata.get("file_path").and_then(Value::as_str) else {
            continue;
        };
        if !Path::new(file_path).exists() {
            continue;
        }
        if crate::lifecycle::apple_card_already_ran(root, &timestamp, false) {
            continue;
        }
        if hint == Some("apple_health")
            && solstone_core_import_sources::body_status::read(root, &timestamp).is_some_and(
                |(code, generation)| {
                    generation == 1
                        && solstone_core_import_sources::body_status::class_of(&code)
                            != solstone_core_import_sources::body_status::StopClass::Stopped
                },
            )
        {
            continue;
        }
        let projection = solstone_core_import::project_import_result(root, &timestamp);
        if projection.status == solstone_core_import::ProjectionStatus::Pending
            && projection.raw_publication.is_none()
        {
            let source_slug = hint
                .filter(|value| !value.is_empty())
                .unwrap_or(projection.source_type.as_str())
                .to_owned();
            let swept_after_hour = matches!(source_slug.as_str(), "apple_health" | "strava");
            let display_name = source_display_localized(locale, &source_slug)
                .or_else(|| source_display_localized(locale, &projection.source_type))
                .unwrap_or(projection.source_display);
            let file_name = metadata
                .get("original_filename")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let preview_size = metadata.get("preview").and_then(|p| p.get("size"));
            let days = preview_size
                .and_then(|s| s.get("days"))
                .and_then(Value::as_u64);
            let thoughts = preview_size
                .and_then(|s| s.get("estimated_thoughts"))
                .and_then(Value::as_u64);
            items.push(PendingReviewEntry {
                id: timestamp,
                source_slug,
                display_name,
                file_name,
                days,
                thoughts,
                swept_after_hour,
            });
        }
    }
    items.sort_by(|left, right| right.id.cmp(&left.id));
    items
}

pub(crate) async fn detail(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<AppState>,
    AxumPath(timestamp): AxumPath<String>,
) -> Response {
    let locale = response_locale(selected_locale);
    if solstone_core_import::validate_timestamp(&timestamp).is_err() {
        return import_not_found("Import not found");
    }
    crate::lifecycle::maybe_sweep_abandoned_uploads(&state.root);
    let guard = crate::start_lock::acquire(&state.root, &timestamp).await;
    match tokio::task::spawn_blocking(move || {
        let _guard = guard;
        detail_sync(state, timestamp, locale)
    })
    .await
    {
        Ok(response) => response,
        Err(_) => json_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error": text(locale, "journal.window.import.response.error.could.not.read.progress")}),
        ),
    }
}

fn detail_sync(state: AppState, timestamp: String, locale: &str) -> Response {
    let Ok((info, mut projection)) = load_projected_import(&state.root, &timestamp, locale) else {
        return import_not_found("Import not found");
    };
    let directory = state.root.join("imports").join(&timestamp);
    let mut body = Map::new();
    body.insert("timestamp".into(), json!(timestamp));
    body.insert(
        "import_json".into(),
        object_from_file(&directory.join("import.json"))
            .map(Value::Object)
            .unwrap_or(Value::Null),
    );
    let published = projection.raw_publication.is_some();
    let imported = projection
        .raw_publication
        .take()
        .filter(Value::is_object)
        .unwrap_or(Value::Null);
    let mut saved_start = body
        .get("import_json")
        .and_then(|value| {
            serde_json::from_value::<solstone_core_import::ImportMetadata>(value.clone()).ok()
        })
        .map_or(
            solstone_core_import::saved_start::SavedStartState::Unknown,
            |metadata| solstone_core_import::saved_start::saved_start_state(&metadata, &timestamp),
        );
    if body
        .get("import_json")
        .and_then(Value::as_object)
        .is_some_and(crate::audio_archive::selected)
    {
        body.insert(
            "archive_active".into(),
            json!(
                state
                    .route
                    .as_ref()
                    .is_some_and(|slot| slot.retains(&timestamp))
            ),
        );
        for key in ["archive_run_id", "archive_lookup_unknown"] {
            if let Some(value) = info.values.get(key) {
                body.insert(key.into(), value.clone());
            }
        }
    }
    if let Ok(segments) = value_from_file(&directory.join("segments.json")) {
        body.insert("segments_json".into(), segments);
    }
    if untimed_transcript(&state.root, Some(&imported)) {
        body.insert("untimed_transcript".into(), json!(true));
    }
    // Whether the page offers deleting it whole: not while it runs or waits to.
    body.insert(
        "deletable".into(),
        json!(
            !matches!(
                projection.status,
                solstone_core_import::ProjectionStatus::Running
                    | solstone_core_import::ProjectionStatus::Pending
            ) && solstone_core_import::import_trash::deletes_here(
                &solstone_core_import::import_trash::source_of(&state.root, &timestamp)
            )
        ),
    );
    let active = state
        .route
        .as_ref()
        .is_some_and(|slot| slot.retains(&timestamp));
    if saved_start == solstone_core_import::saved_start::SavedStartState::Eligible
        && (active
            || projection.status != solstone_core_import::ProjectionStatus::Pending
            || published)
    {
        saved_start = solstone_core_import::saved_start::SavedStartState::Unknown;
    }
    body.insert(
        "saved_start".into(),
        json!({"state": saved_start, "active": active}),
    );
    // A journal-archive merge records its results in import.json; imports from earlier
    // builds carry them in imported.json.
    let started = body.get("import_json").cloned().unwrap_or(Value::Null);
    let records = [&imported, &started];
    let recorded = |key: &str| {
        records
            .iter()
            .find_map(|record| record.get(key).filter(|value| !value.is_null()))
            .cloned()
    };
    if projection.merge_summary.is_some()
        && let (Some(decisions), Some(staging)) = (
            recorded("merge_log_path").and_then(|value| value.as_str().map(ToOwned::to_owned)),
            recorded("merge_staging_path").and_then(|value| value.as_str().map(ToOwned::to_owned)),
        )
    {
        body.insert(
            "merge_artifact_paths".into(),
            json!({"decisions": decisions, "staging": staging}),
        );
    }
    if let Some(errors) = recorded("summary_errors")
        .and_then(|errors| errors.as_array().cloned())
        .filter(|errors| !errors.is_empty())
    {
        body.insert("summary_errors".into(), Value::Array(errors));
    }
    let finished_at = projection
        .attempt
        .as_ref()
        .and_then(|attempt| attempt.finished_at_ms)
        .and_then(|ms| jiff::Timestamp::from_millisecond(ms as i64).ok())
        .map(|time| {
            let local = solstone_core_journal_config::owner_zone(&state.root).to_datetime(time);
            json!(local.strftime("%Y-%m-%dT%H:%M:%S").to_string())
        })
        .or_else(|| {
            recorded("processing_completed")
                .or_else(|| recorded("processing_failed"))
                .filter(Value::is_string)
        });
    for (key, value) in [
        ("finished_at", finished_at),
        (
            "principal_collision",
            projection.principal_collision.clone(),
        ),
        ("merge_summary", projection.merge_summary.clone()),
        (
            "staged_entities",
            projection
                .staged_entities
                .as_ref()
                .and_then(|s| serde_json::to_value(s).ok()),
        ),
    ] {
        if let Some(value) = value {
            body.insert(key.into(), value);
        }
    }
    if projection.is_native() {
        body.extend(projection.native_row_overlay());
        // Same lowercase display name the list row carries for this source, when the
        // source has an upload tile. A source_type with no tile (e.g. `audio`) falls
        // back to the projection's own computed display rather than the raw source_type.
        // A file the retired audio-folder sync brought in is named for the folder;
        // an audio file the owner chose is plain audio.
        if projection.source_type == "audio"
            && solstone_core_import::sync_state::SyncMadeImports::read(&state.root)
                .made_by_audio_folder(&state.root, &timestamp)
        {
            body.insert(
                "source_display".into(),
                json!(text(
                    locale,
                    "journal.window.import.import.source.names.audio.audio.folder"
                )),
            );
        } else if let Some(display) = source_display_localized(locale, &projection.source_type) {
            body.insert("source_display".into(), json!(display));
        } else {
            body.insert("source_display".into(), json!(projection.source_display));
        }
    }
    if body["import_json"]["preview"]["size"]["plan_digest"].is_string()
        && let Some(finish) = info.values.get("finish")
    {
        body.insert("finish".into(), finish.clone());
    }
    body.insert(
        "status".into(),
        info.values
            .get("status")
            .cloned()
            .unwrap_or_else(|| json!("pending")),
    );
    body.insert(
        "error".into(),
        info.values.get("error").cloned().unwrap_or(Value::Null),
    );
    body.insert(
        "error_stage".into(),
        info.values
            .get("error_stage")
            .cloned()
            .unwrap_or(Value::Null),
    );
    body.insert(
        "thinking".into(),
        crate::progress::read(&state.root, &timestamp),
    );
    let apple = crate::body_state::apple_imports(&state.root);
    crate::body_state::overlay(locale, &state.root, &timestamp, &mut body, &apple);
    let mut imported = imported;
    shorten_lists(&mut imported);
    body.insert("imported_json".into(), imported);
    json_response(StatusCode::OK, Value::Object(body))
}

/// The page prints this record as it stands, and a large import's lists every segment and file
/// it wrote. Keep the start of each long list, and say beside it how many there were. The page
/// lists `all_created_files`, which older imports carry, row by row, so that one stays whole.
fn shorten_lists(value: &mut Value) {
    const SHOWN: usize = 100;
    let Value::Object(fields) = value else {
        return;
    };
    let mut totals = Vec::new();
    for (key, field) in fields.iter_mut() {
        match field {
            Value::Array(rows) if rows.len() > SHOWN && key != "all_created_files" => {
                totals.push((format!("{key}_total"), json!(rows.len())));
                rows.truncate(SHOWN);
            }
            Value::Object(_) => shorten_lists(field),
            _ => {}
        }
    }
    fields.extend(totals);
}

/// Whether a text import landed untimed: a segment it published says, in its header, that
/// no entry's time was read from the file.
fn untimed_transcript(root: &Path, imported: Option<&Value>) -> bool {
    let Some(segments) = imported
        .and_then(|record| record.get("segments"))
        .and_then(Value::as_array)
    else {
        return false;
    };
    let plain =
        |part: &str| !part.is_empty() && !part.contains(['/', '\\']) && !matches!(part, "." | "..");
    segments.iter().any(|segment| {
        let field = |key| segment.get(key).and_then(Value::as_str).unwrap_or("");
        let (day, stream, key) = (field("day"), field("stream"), field("segment"));
        if !stream.starts_with("import.text") || ![day, stream, key].into_iter().all(plain) {
            return false;
        }
        let path = root
            .join("chronicle")
            .join(day)
            .join(stream)
            .join(key)
            .join("conversation_transcript.jsonl");
        let Ok(file) = fs::File::open(path) else {
            return false;
        };
        let mut header = String::new();
        if BufRead::read_line(&mut BufReader::new(file), &mut header).is_err() {
            return false;
        }
        serde_json::from_str::<Value>(&header)
            .ok()
            .and_then(|header| header.get("untimed").and_then(Value::as_bool))
            == Some(true)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    // A minimal native-producer import.json: enough for `is_native()` (via the attempt
    // block) and a stamped source_type, without a publication record — the display
    // fallback under test does not depend on how source_type was derived.
    fn write_native_attempt(journal: &Path, id: &str, source_type: &str) {
        let dir = journal.join("imports").join(id);
        fs::create_dir_all(&dir).unwrap();
        let metadata = json!({
            "original_filename": "meeting.m4a",
            "source_type": source_type,
            "task_id": id,
            "attempt": {
                "attempt_id": format!("{id}:1"),
                "generation": 1,
                "state": "completed",
                "started_at_ms": 1_000,
            }
        });
        fs::write(
            dir.join("import.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
    }

    #[tokio::test]
    async fn an_apple_card_upload_that_stopped_early_is_listed_as_one_and_offered_for_delete() {
        // Saved as a generic upload, stopped by the journal before it wrote a
        // manifest: found walking the card in a browser, where it read "Text",
        // the filter offered "text", and the whole-import delete was offered.
        let dir = tempdir().unwrap();
        let id = "20261109_225511";
        let import = dir.path().join("imports").join(id);
        fs::create_dir_all(&import).unwrap();
        let metadata = json!({
            "original_filename": "export.zip",
            "source": "text",
            "source_hint": "apple_health",
            "task_id": id,
            "attempt": {"attempt_id": format!("{id}:1"), "generation": 1, "state": "unconfirmed",
                "started_at_ms": 1_000, "finished_at_ms": 2_000, "failure_reason": "import failed"},
        });
        fs::write(
            import.join("import.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
        let state = AppState {
            root: dir.path().to_path_buf(),
            route: None,
        };
        let response = list(None, State(state.clone()), Query(HashMap::new())).await;
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        let row = &body["imports"][0];
        assert_eq!(row["source_display"], "Apple Health", "{row}");
        assert_eq!(row["body_state"], "stopped", "{row}");
        assert_eq!(row["deletable"], true, "{row}");
        assert_eq!(body["source_options"], json!(["apple_health"]), "{body}");
        let detail = detail(None, State(state), axum::extract::Path(id.to_owned())).await;
        let bytes = axum::body::to_bytes(detail.into_body(), usize::MAX)
            .await
            .unwrap();
        let detail: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(detail["deletable"], true, "{detail}");
    }

    #[tokio::test]
    async fn source_choices_cover_history_while_pages_and_totals_match_filter() {
        let dir = tempdir().unwrap();
        for (id, source_type) in [
            ("20260101_120000", "image"),
            ("20260102_120000", "text"),
            ("20260103_120000", "text"),
        ] {
            write_native_attempt(dir.path(), id, source_type);
        }
        let state = AppState {
            root: dir.path().to_path_buf(),
            route: None,
        };
        for (filter, page, expected_total, expected_source) in [
            ("", "1", 3, "text"),
            ("image", "1", 1, "image"),
            ("text", "2", 2, "text"),
        ] {
            let query = HashMap::from([
                ("source".into(), filter.into()),
                ("page".into(), page.into()),
                ("per_page".into(), "1".into()),
            ]);
            let response = list(None, State(state.clone()), Query(query)).await;
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(body["source_options"], json!(["image", "text"]));
            assert_eq!(body["total"], expected_total);
            assert_eq!(body["pages"], expected_total);
            assert_eq!(body["imports"].as_array().unwrap().len(), 1);
            assert_eq!(body["imports"][0]["source_type"], expected_source);
        }
    }

    #[tokio::test]
    async fn a_syncs_runs_leave_history_and_an_owners_imports_stay() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        let chosen = "20260101_120000";
        let plaud = "20260102_120000";
        let folder = "20260103_120000";
        let oura = "20260104_120000";
        for id in [chosen, plaud, folder] {
            write_native_attempt(root, id, "audio");
        }
        write_native_attempt(root, oura, "oura");
        let set = |id: &str, key: &str, value: &str| {
            let path = root.join("imports").join(id).join("import.json");
            let mut record: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            record[key] = json!(value);
            fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
        };
        set(chosen, "source_hash", "sha256:owner");
        set(plaud, "plaud_file_id", "plaud-1");
        set(folder, "source_hash", "sha256:folder");
        fs::write(
            root.join("imports").join("audio.json"),
            serde_json::to_vec(&json!({"backend": "audio", "files": {
                "talk.m4a": {"status": "imported", "hash": "sha256:folder"},
                "skipped.m4a": {"status": "skipped", "hash": "sha256:owner"},
            }}))
            .unwrap(),
        )
        .unwrap();
        let state = AppState {
            root: root.to_path_buf(),
            route: None,
        };
        let response = list(None, State(state.clone()), Query(HashMap::new())).await;
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        let listed: Vec<&str> = body["imports"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["timestamp"].as_str().unwrap())
            .collect();
        // Oura stays listed until it has a home that deletes a whole run.
        assert_eq!(listed, [oura, chosen]);
        assert_eq!(body["total"], 2);
        // A sync's run keeps its own page, where the owner deletes it whole.
        let detail = detail_sync(state.clone(), plaud.to_owned(), "en");
        assert_eq!(detail.status(), StatusCode::OK);
        let locale = response_locale(None);
        let folder_detail = detail_sync(state.clone(), folder.to_owned(), locale);
        assert_eq!(folder_detail.status(), StatusCode::OK);
        // The folder's file is named for the folder; the owner's own pick is not.
        let display = |response: Response| async move {
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            serde_json::from_slice::<Value>(&bytes).unwrap()["source_display"].clone()
        };
        let folder_word = text(
            locale,
            "journal.window.import.import.source.names.audio.audio.folder",
        );
        assert_eq!(display(folder_detail).await, folder_word);
        let chosen_display = display(detail_sync(state, chosen.to_owned(), locale)).await;
        assert_ne!(chosen_display, folder_word);
        assert_eq!(chosen_display, "audio");
    }

    #[test]
    fn every_offered_time_zone_is_one_the_journal_reads() {
        let names = time_zone_names();
        assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(!names.iter().any(|name| name == "Factory"));
        for expected in ["America/Denver", "Asia/Calcutta", "US/Mountain", "UTC"] {
            assert!(names.iter().any(|name| name == expected), "{expected}");
        }
        for name in names {
            let zone = solstone_core_journal_config::parse_zone(name);
            assert_eq!(
                zone.as_ref().and_then(jiff::tz::TimeZone::iana_name),
                Some(name.as_str())
            );
        }
    }

    #[test]
    fn a_source_type_with_no_upload_tile_still_gets_a_display_name() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260101_120000");
        write_native_attempt(journal, id, "audio");

        let info = load_import_info(journal, id).unwrap();
        assert_eq!(info.values["source_type"], "audio");
        assert_eq!(
            info.values["source_display"], "audio",
            "no SOURCES tile is named audio; the row must not go blank, and house casing \
             stays lowercase for a served list's own display name: {info:?}"
        );
    }

    #[test]
    fn a_source_type_with_an_upload_tile_is_unaffected_by_the_no_tile_fallback() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260101_120001");
        write_native_attempt(journal, id, "image");

        let info = load_import_info(journal, id).unwrap();
        // Set by the pre-existing tile-gated path, not by the new fallback (which never
        // fires here because a tile exists) — this pins that the fallback is additive.
        assert_eq!(info.values["source_display"], "Image", "{info:?}");
    }

    #[tokio::test]
    async fn the_detail_route_says_when_a_text_import_landed_untimed() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        for (id, segment, header, untimed) in [
            (
                "20260101_120003",
                "120003_300",
                json!({"untimed": true}),
                true,
            ),
            (
                "20260101_130000",
                "130000_300",
                json!({"topics": "plans"}),
                false,
            ),
        ] {
            write_native_attempt(journal, id, "text");
            fs::write(
                journal.join("imports").join(id).join("imported.json"),
                serde_json::to_vec(&json!({"segments": [
                    {"day": "20260101", "stream": "import.text", "segment": segment}
                ]}))
                .unwrap(),
            )
            .unwrap();
            let segment_dir = journal.join("chronicle/20260101/import.text").join(segment);
            fs::create_dir_all(&segment_dir).unwrap();
            fs::write(
                segment_dir.join("conversation_transcript.jsonl"),
                format!(
                    "{header}\n{}\n",
                    json!({"start": "00:00:00", "text": "hello", "source": "import"})
                ),
            )
            .unwrap();

            let state = AppState {
                root: journal.to_path_buf(),
                route: None,
            };
            let response = detail(None, State(state), AxumPath(id.to_owned())).await;
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(
                body.get("untimed_transcript") == Some(&json!(true)),
                untimed,
                "{body:?}"
            );
        }
    }

    #[tokio::test]
    async fn the_detail_route_names_an_audio_row_instead_of_the_raw_source_type() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260101_120002");
        write_native_attempt(journal, id, "audio");

        let state = AppState {
            root: journal.to_path_buf(),
            route: None,
        };
        let response = detail(None, State(state), AxumPath(id.to_owned())).await;
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["source_display"], "audio", "{body:?}");
    }

    #[tokio::test]
    async fn the_detail_route_names_a_text_row_from_the_catalog_not_the_importer() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260101_120004");
        write_native_attempt(journal, id, "text");

        let state = AppState {
            root: journal.to_path_buf(),
            route: None,
        };
        let response = detail(None, State(state), AxumPath(id.to_owned())).await;
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            body["source_display"],
            text(
                response_locale(None),
                "journal.window.import.import.source.names.text.text"
            ),
            "{body:?}"
        );
    }

    #[tokio::test]
    async fn list_and_detail_project_completed_attempt_only_archive_as_success() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260809_120000");
        let import_dir = journal.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();
        let metadata = json!({
            "original_filename": "archive.zip",
            "source_type": "journal_archive",
            "source_hint": "journal_archive",
            "task_id": id,
            "attempt": {
                "attempt_id": format!("{id}:1"),
                "generation": 1,
                "state": "completed",
                "started_at_ms": 1_000,
            }
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();

        let state = AppState {
            root: journal.to_path_buf(),
            route: None,
        };

        // Test list endpoint
        let list_resp = list(None, State(state.clone()), Query(HashMap::new())).await;
        let list_bytes = axum::body::to_bytes(list_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let list_body: Value = serde_json::from_slice(&list_bytes).unwrap();
        let imports = list_body["imports"].as_array().expect("imports array");
        let row = imports
            .iter()
            .find(|r| r["timestamp"] == id)
            .expect("row exists");
        assert_eq!(row["status"], "success", "{row:?}");
        assert_eq!(row["source_type"], "journal_archive", "{row:?}");
        assert!(row["error"].is_null(), "{row:?}");

        // Test detail endpoint
        let response = detail(None, State(state), AxumPath(id.to_owned())).await;
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["status"], "success", "{body:?}");
        assert_eq!(body["source_type"], "journal_archive", "{body:?}");
        assert!(body["error"].is_null(), "{body:?}");
    }

    #[tokio::test]
    async fn lock_failed_import_surfaces_safe_error_string_without_raw_path() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260809_120001");
        let import_dir = journal.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();
        let metadata = json!({
            "source_type": "journal_archive",
            "source_hint": "journal_archive",
            "attempt": {
                "attempt_id": format!("{id}:1"),
                "generation": 1,
                "state": "unconfirmed",
                "started_at_ms": 1_000,
                "finished_at_ms": 2_000,
                "duration_ms": 1_000,
                "failure_reason": "import failed"
            }
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();

        let state = AppState {
            root: journal.to_path_buf(),
            route: None,
        };

        // Test list endpoint
        let list_resp = list(None, State(state.clone()), Query(HashMap::new())).await;
        let list_bytes = axum::body::to_bytes(list_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let list_body: Value = serde_json::from_slice(&list_bytes).unwrap();
        let imports = list_body["imports"].as_array().expect("imports array");
        let row = imports
            .iter()
            .find(|r| r["timestamp"] == id)
            .expect("row exists");
        assert_eq!(row["status"], "failed", "{row:?}");
        assert_eq!(row["error"], "import failed", "{row:?}");

        // Test detail endpoint
        let response = detail(None, State(state), AxumPath(id.to_owned())).await;
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["status"], "failed", "{body:?}");
        assert_eq!(body["error"], "import failed", "{body:?}");

        // Assert neither error nor any detail field exposes the absolute journal path
        let raw_path = journal.to_string_lossy();
        fn assert_no_path(val: &Value, raw_path: &str) {
            match val {
                Value::String(s) => {
                    assert!(
                        !s.contains(raw_path),
                        "value contained raw journal path: {s}"
                    );
                }
                Value::Array(arr) => {
                    for item in arr {
                        assert_no_path(item, raw_path);
                    }
                }
                Value::Object(map) => {
                    for (k, v) in map {
                        assert!(!k.contains(raw_path), "key contained raw journal path: {k}");
                        assert_no_path(v, raw_path);
                    }
                }
                _ => {}
            }
        }
        assert_no_path(&body, &raw_path);
        assert_no_path(&list_body, &raw_path);
    }

    #[tokio::test]
    async fn list_emits_needs_review_only_for_eligible_confirmation_required_staged_imports() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let seed = |id: &str, filename: Option<&str>, extra: Value| {
            let import_dir = journal.join("imports").join(id);
            fs::create_dir_all(&import_dir).unwrap();
            let file_path = import_dir.join("export.zip");
            if let Some(bytes) = filename {
                fs::write(&file_path, bytes.as_bytes()).unwrap();
            }
            let mut meta: solstone_core_import::ImportMetadata = serde_json::from_value(json!({
                "import_id": id,
                "original_filename": "export.zip",
                "file_path": file_path.to_string_lossy(),
                "file_size": 12,
                "source_hash": "0123456789abcdef",
                "source_timestamp": id,
                "source_hint": "apple_health",
                "is_local_path": false,
            }))
            .unwrap();
            solstone_core_import::saved_start::initialize_saved_start(&mut meta, id).unwrap();
            if let Some(src) = extra.as_object() {
                for (k, v) in src {
                    meta.insert(k.clone(), v.clone());
                }
            }
            fs::write(
                import_dir.join("import.json"),
                serde_json::to_vec(&meta).unwrap(),
            )
            .unwrap();
            import_dir
        };

        // Positive: eligible pending Apple Health upload with file on disk.
        let eligible_id = "20261122_150001";
        seed(eligible_id, Some("apple-export"), json!({}));

        // Negative 1: is_local_path = true
        let local_id = "20261122_150002";
        seed(
            local_id,
            Some("apple-export"),
            json!({"is_local_path": true}),
        );

        // Negative 2: audio_archive source_hint
        let audio_id = "20261122_150003";
        seed(
            audio_id,
            Some("audio-zip"),
            json!({"source_hint": "audio_archive"}),
        );

        // Negative 3: raw_publication present (partial imported.json with no status)
        let raw_pub_id = "20261122_150004";
        let raw_pub_dir = seed(raw_pub_id, Some("apple-export"), json!({}));
        fs::write(
            raw_pub_dir.join("imported.json"),
            br#"{"entries_written":0}"#,
        )
        .unwrap();

        // Negative 4: imported.json exists (completed)
        let done_id = "20261122_150005";
        let done_dir = seed(done_id, Some("apple-export"), json!({}));
        fs::write(done_dir.join("imported.json"), br#"{"status":"success"}"#).unwrap();

        // Negative 5: apple_card_already_ran (body-progress.json present)
        let ran_id = "20261122_150006";
        let ran_dir = seed(ran_id, Some("apple-export"), json!({}));
        fs::write(ran_dir.join("body-progress.json"), br#"{"phase":"write"}"#).unwrap();

        // Negative 6: missing staged file on disk
        let missing_file_id = "20261122_150007";
        seed(missing_file_id, None, json!({}));

        // Negative 7: non-confirmation source (e.g. chatgpt plan_failed orphan)
        let chatgpt_id = "20261122_150008";
        seed(
            chatgpt_id,
            Some("conversations.json"),
            json!({"source_hint": "chatgpt"}),
        );

        let state = AppState {
            root: journal.to_path_buf(),
            route: None,
        };
        let list_resp = list(None, State(state), Query(HashMap::new())).await;
        let list_bytes = axum::body::to_bytes(list_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let list_body: Value = serde_json::from_slice(&list_bytes).unwrap();
        let imports = list_body["imports"].as_array().expect("imports array");
        let row_for = |id: &str| {
            imports
                .iter()
                .find(|r| r["timestamp"] == id)
                .unwrap_or_else(|| panic!("row {id} missing from list"))
        };

        assert_eq!(row_for(eligible_id).get("needs_review"), Some(&json!(true)));
        for neg in [
            local_id,
            audio_id,
            raw_pub_id,
            done_id,
            ran_id,
            missing_file_id,
            chatgpt_id,
        ] {
            assert!(
                row_for(neg).get("needs_review").is_none(),
                "negative twin {neg} must omit needs_review: {:?}",
                row_for(neg)
            );
        }

        // Seed 26 newer completed imports so `eligible_id` falls past the default page-1 cap of 25.
        for idx in 1..=26u32 {
            let id = format!("20261123_{idx:06}");
            let dir = journal.join("imports").join(&id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("imported.json"),
                serde_json::to_vec(&json!({
                    "source_type": "chatgpt",
                    "entries_written": 1,
                    "imported_at": 1_763_900_000_i64 + i64::from(idx),
                }))
                .unwrap(),
            )
            .unwrap();
        }
        let filtered_state = AppState {
            root: journal.to_path_buf(),
            route: None,
        };
        let mut q = HashMap::new();
        q.insert("needs_review".to_owned(), "1".to_owned());
        q.insert("per_page".to_owned(), "100".to_owned());
        let filtered_resp = list(None, State(filtered_state), Query(q)).await;
        let filtered_bytes = axum::body::to_bytes(filtered_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let filtered_body: Value = serde_json::from_slice(&filtered_bytes).unwrap();
        let filtered_imports = filtered_body["imports"]
            .as_array()
            .expect("filtered imports");
        assert_eq!(filtered_imports.len(), 1);
        assert_eq!(filtered_imports[0]["timestamp"], eligible_id);
        assert_eq!(filtered_imports[0]["needs_review"], json!(true));
        assert!(filtered_body["active_uploads"].is_array());
    }

    #[test]
    fn evernote_finish_display_projects_verified_receipt_and_rejects_tamper() {
        use solstone_core_import_sources::evernote::copy::{
            FINISH_DISPLAY_FILE, FinishCounts, FinishDisplay,
        };

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let id = "20261123_120000";
        let dir = root.join("imports").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let counts = FinishCounts {
            new_count: 1,
            changed: 0,
            attachments: 1,
            future: 0,
            undated: 0,
            ended_early: false,
            matched: 0,
        };
        let english = counts.render(ENGLISH);
        std::fs::write(dir.join("finish.txt"), &english).unwrap();
        let display = FinishDisplay::new(counts, &english);
        std::fs::write(
            dir.join(FINISH_DISPLAY_FILE),
            serde_json::to_vec(&display).unwrap(),
        )
        .unwrap();

        let en_info = load_import_info_for_locale(root, id, ENGLISH).unwrap();
        assert_eq!(en_info.values["finish"], english);

        let locale = solstone_core_convey_http::window_catalog::packaged_locale(Some("en-XA"));
        let loc_info = load_import_info_for_locale(root, id, locale).unwrap();
        if locale == ENGLISH {
            assert_eq!(loc_info.values["finish"], english);
        } else {
            assert_ne!(loc_info.values["finish"], english);
            std::fs::write(dir.join("finish.txt"), format!("{english}\ntampered")).unwrap();
            let tampered = load_import_info_for_locale(root, id, locale).unwrap();
            assert_eq!(tampered.values["finish"], format!("{english}\ntampered"));
        }
    }

    #[test]
    fn projected_status_errors_localize_known_tokens_and_keep_raw_errors() {
        let locale = solstone_core_convey_http::window_catalog::packaged_locale(Some("en-XA"));
        for known in [
            solstone_core_import::metadata::IMPORT_FAILED_REASON,
            solstone_core_import::metadata::IMPORT_UNCONFIRMED_REASON,
            "import status unavailable",
            "Import never completed",
        ] {
            assert_eq!(localize_projected_error(ENGLISH, known), known);
            let localized = localize_projected_error(locale, known);
            if locale == ENGLISH {
                assert_eq!(localized, known);
            } else {
                assert_ne!(localized, known);
            }
        }
        let custom = "legacy custom parser detail";
        assert_eq!(localize_projected_error(ENGLISH, custom), custom);
        assert_eq!(localize_projected_error(locale, custom), custom);
    }

    #[test]
    fn pending_review_count_matches_staged_confirmation_imports_without_sweeping() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        assert_eq!(pending_review_count(root, None), 0);

        // Staged confirmation-required import (eligible) -> counted
        let staged_id = "20261124_100000";
        let staged_dir = root.join("imports").join(staged_id);
        fs::create_dir_all(&staged_dir).unwrap();
        let payload_file = staged_dir.join("export.zip");
        fs::write(&payload_file, b"PK\x03\x04test").unwrap();
        let mut staged_meta = json!({
            "import_id": staged_id,
            "file_path": payload_file.to_string_lossy(),
            "file_size": 8,
            "source_hash": "a".repeat(64),
            "source_timestamp": "2026-11-24T10:00:00Z",
            "source_hint": "strava",
            "confirmation_required": true
        })
        .as_object()
        .cloned()
        .unwrap();
        solstone_core_import::saved_start::initialize_saved_start(&mut staged_meta, staged_id)
            .unwrap();
        fs::write(
            staged_dir.join("import.json"),
            serde_json::to_vec(&staged_meta).unwrap(),
        )
        .unwrap();
        assert_eq!(pending_review_count(root, None), 1);

        // Completed import with imported.json -> short-circuited and not counted
        let done_id = "20261124_110000";
        let done_dir = root.join("imports").join(done_id);
        fs::create_dir_all(&done_dir).unwrap();
        let done_file = done_dir.join("export.zip");
        fs::write(&done_file, b"PK\x03\x04done").unwrap();
        let mut done_meta = json!({
            "import_id": done_id,
            "file_path": done_file.to_string_lossy(),
            "file_size": 8,
            "source_hash": "b".repeat(64),
            "source_timestamp": "2026-11-24T11:00:00Z",
            "source_hint": "strava",
            "confirmation_required": true
        })
        .as_object()
        .cloned()
        .unwrap();
        solstone_core_import::saved_start::initialize_saved_start(&mut done_meta, done_id).unwrap();
        fs::write(
            done_dir.join("import.json"),
            serde_json::to_vec(&done_meta).unwrap(),
        )
        .unwrap();
        fs::write(done_dir.join("imported.json"), br#"{"entries_written":5}"#).unwrap();
        assert_eq!(pending_review_count(root, None), 1);
        let summaries = pending_review_summaries(root, None);
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0]["id"], staged_id);
        assert_eq!(summaries[0]["swept_after_hour"], true);
        assert!(!summaries[0]["source"].as_str().unwrap_or("").is_empty());

        for (extra_id, hint) in [
            ("20261124_120100", "apple_health"),
            ("20261124_120200", "chatgpt"),
            ("20261124_120300", "ics"),
        ] {
            let extra_dir = root.join("imports").join(extra_id);
            fs::create_dir_all(&extra_dir).unwrap();
            let extra_file = extra_dir.join("export.zip");
            fs::write(&extra_file, b"PK\x03\x04extra").unwrap();
            let mut extra_meta = json!({
                "import_id": extra_id,
                "file_path": extra_file.to_string_lossy(),
                "file_size": 9,
                "source_hash": "c".repeat(64),
                "source_timestamp": "2026-11-24T12:05:00Z",
                "source_hint": hint,
                "confirmation_required": true
            })
            .as_object()
            .cloned()
            .unwrap();
            solstone_core_import::saved_start::initialize_saved_start(&mut extra_meta, extra_id)
                .unwrap();
            fs::write(
                extra_dir.join("import.json"),
                serde_json::to_vec(&extra_meta).unwrap(),
            )
            .unwrap();
        }
        assert_eq!(pending_review_count(root, None), 4);
        let capped = pending_review_summaries(root, None);
        assert_eq!(capped.len(), 3);
        assert_eq!(capped[0]["id"], "20261124_120300");
        assert_eq!(capped[0]["swept_after_hour"], false);
        assert_eq!(capped[1]["id"], "20261124_120200");
        assert_eq!(capped[1]["swept_after_hour"], false);
        assert_eq!(capped[2]["id"], "20261124_120100");
        assert_eq!(capped[2]["swept_after_hour"], true);
        assert!(
            payload_file.exists(),
            "read-only count never sweeps staged files"
        );
    }

    #[test]
    fn apple_notes_is_excluded_from_journal_web_import_sources() {
        assert!(
            SOURCES.iter().all(|source| source.name != "apple_notes"),
            "Apple Notes is only usable locally in the macOS app and must stay absent from the journal's web import sources"
        );
    }

    /// What the imports view shows, searches and explains. Turning either hold off
    /// brings its name back here.
    #[tokio::test]
    async fn nothing_offered_names_a_held_source_or_held_chats() {
        use crate::corpus::tests::{json_request, request};
        use axum::http::StatusCode;

        let dir = crate::test_support::populated_root();
        let (_, listed) = json_request(dir.path(), "GET", "/app/import/api/sources").await;
        let phone = super::catalog_importers("en-US", true);
        let computer = super::catalog_importers("en-US", false);
        let (status, _, _, guide) =
            request(dir.path(), "GET", "/app/import/api/guide/facebook", None).await;
        assert_eq!(status, StatusCode::OK);
        let guide = String::from_utf8(guide).unwrap();

        for rows in [listed["items"].as_array().unwrap(), &phone, &computer] {
            let shown = json!(rows).to_string().to_lowercase();
            assert!(!shown.contains("linkedin") && !shown.contains("messenger"));
            // The two lists call a source's name by different keys.
            let facebook = rows
                .iter()
                .find(|row| row["name"] == "facebook" || row["slug"] == "facebook")
                .expect("facebook is offered");
            assert!(!facebook.to_string().contains("chats"), "{facebook}");
        }
        // The guide's one mention says chats stay out.
        assert_eq!(guide.matches("Messenger").count(), 1, "{guide}");
        assert!(guide.contains("this import doesn't bring in videos or Messenger chats."));

        // An import already stored keeps its name and icon.
        assert!(super::source("linkedin").is_some());
        assert!(super::source_icon("linkedin").is_some());
    }

    #[tokio::test]
    async fn sources_endpoint_includes_catalog_fields_categories_and_omits_apple_health_on_embedded_mobile()
     {
        use axum::body::{Body, to_bytes};
        use axum::http::{Request, StatusCode};
        use tower::ServiceExt;

        let dir = tempdir().unwrap();

        let resp = crate::routes(dir.path().to_path_buf())
            .oneshot(
                Request::get("/app/import/api/sources")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let desktop: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap();

        let categories = desktop["categories"].as_array().expect("categories array");
        let cat_slugs: Vec<&str> = categories
            .iter()
            .filter_map(|row| row["slug"].as_str())
            .collect();
        assert!(cat_slugs.contains(&"popular"));
        assert!(cat_slugs.contains(&"all"));

        let sources = desktop["items"].as_array().expect("items array");
        assert_eq!(sources.len(), super::offered(false).count());

        let old_blogs = sources
            .iter()
            .find(|row| row["name"] == "old_blogs")
            .expect("old_blogs");
        assert_eq!(old_blogs["icon"], "book-open");
        assert_eq!(
            old_blogs["family"],
            json!([
                "WordPress",
                "Blogger",
                "Tumblr",
                "LiveJournal",
                "Dreamwidth"
            ])
        );
        assert_eq!(old_blogs["generic_catchall"], false);
        let day_one = sources
            .iter()
            .find(|row| row["name"] == "day_one")
            .expect("day_one");
        let ics = sources
            .iter()
            .find(|row| row["name"] == "ics")
            .expect("ics");
        assert!(
            day_one["catalog_rank"].as_u64().unwrap() < ics["catalog_rank"].as_u64().unwrap(),
            "popular brand sources must expose lower catalog_rank than non-popular ones"
        );

        let takeout = sources
            .iter()
            .find(|row| row["name"] == "google_takeout")
            .expect("google_takeout");
        assert_eq!(takeout["family"], json!(["Google Keep", "Blogger"]));

        for catchall in ["document", "image", "recording", "quick"] {
            let row = sources
                .iter()
                .find(|row| row["name"] == catchall)
                .unwrap_or_else(|| panic!("missing {catchall}"));
            assert_eq!(row["generic_catchall"], true);
        }

        let apple_health = sources
            .iter()
            .find(|row| row["name"] == "apple_health")
            .expect("apple_health on desktop");
        assert_eq!(apple_health["heavy_desktop"], true);

        // Embedded mobile omits apple_health while keeping categories[] and other brand sources.
        let route = std::sync::Arc::new(crate::ImportRouteSlot::new());
        let mobile_resp = crate::routes_with_embedded(dir.path().to_path_buf(), route)
            .oneshot(
                Request::get("/app/import/api/sources")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(mobile_resp.status(), StatusCode::OK);
        let mobile: Value =
            serde_json::from_slice(&to_bytes(mobile_resp.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        let mobile_names: Vec<&str> = mobile["items"]
            .as_array()
            .expect("mobile items")
            .iter()
            .filter_map(|row| row["name"].as_str())
            .collect();
        assert!(!mobile_names.contains(&"apple_health"));
        assert!(mobile_names.contains(&"day_one"));
        assert!(!mobile["categories"].as_array().unwrap().is_empty());
    }
}
