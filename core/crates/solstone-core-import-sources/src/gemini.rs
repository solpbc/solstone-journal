// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only Gemini Takeout detection, preview, and planning.

use std::path::Path;

use jiff::tz::TimeZone;
use serde_json::{Map, Value};
use solstone_core_import::ImportPreview;

use crate::shared::{
    ParsedEntry, PlannedThread, SourcePathKind, ThreadTitleFallback, has_extension, parse_iso_utc,
    plan_entries, read_json_file, read_zip_json, read_zip_member, source_path_kind,
};
use crate::{ImportPlan, SkipLocator, SkipReason, SkippedEntry, SourceError};

const ACTIVITY_PATHS: [&str; 4] = [
    "Takeout/My Activity/Gemini Apps/MyActivity.json",
    "My Activity/Gemini Apps/MyActivity.json",
    "Takeout/My Activity/Bard/MyActivity.json",
    "My Activity/Bard/MyActivity.json",
];

/// Detect a Gemini Takeout archive, JSON export, or export directory.
pub fn detect(path: &Path) -> Result<bool, SourceError> {
    match source_path_kind(path)? {
        SourcePathKind::File if has_extension(path, "zip") => {
            for activity_path in ACTIVITY_PATHS {
                if read_zip_member(path, activity_path)?.is_some() {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        SourcePathKind::File if has_extension(path, "json") => {
            let value = read_json_file(path, "Gemini activities")?;
            let Some(first) = value.as_array().and_then(|activities| activities.first()) else {
                return Ok(false);
            };
            let Some(first) = first.as_object() else {
                return Ok(false);
            };
            Ok(first.contains_key("header") && first.contains_key("time"))
        }
        SourcePathKind::Directory => Ok(ACTIVITY_PATHS
            .iter()
            .any(|activity_path| path.join(activity_path).is_file())
            || path.join("MyActivity.json").is_file()),
        SourcePathKind::File | SourcePathKind::Other => Ok(false),
    }
}

/// Preview the atomic message count and local date range for Gemini activities.
pub fn preview(path: &Path, zone: &TimeZone) -> Result<ImportPreview, SourceError> {
    let plan = plan(path, zone)?;
    let locale = solstone_core_cli_copy::cli_locale();
    let messages = crate::save::cardinal_count(
        locale,
        "journal.cli.importer.count.message",
        plan.item_count,
    );
    Ok(ImportPreview {
        date_range: plan.date_range,
        item_count: plan.item_count,
        entity_count: 0,
        summary: solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.importer.preview.gemini",
            [("messages", &messages)],
        ),
    })
}

/// Parse Gemini activities into a write-free segment plan on the given zone's days.
pub fn plan(path: &Path, zone: &TimeZone) -> Result<ImportPlan, SourceError> {
    plan_with_previous(path, zone, &mut std::collections::BTreeMap::new())
}

pub(crate) fn plan_with_previous(
    path: &Path,
    zone: &TimeZone,
    previous: &mut std::collections::BTreeMap<usize, String>,
) -> Result<ImportPlan, SourceError> {
    let value = load_activities(path)?;
    let activities = value
        .as_array()
        .ok_or_else(|| SourceError::InvalidJsonShape {
            path: path.to_owned(),
            context: "Gemini activities",
        })?;
    let mut entries = Vec::new();
    let mut skipped = Vec::new();
    let mut threads = Vec::with_capacity(activities.len());
    for (activity_index, activity) in activities.iter().enumerate() {
        let (title, title_fallback) = activity_title(activity, activity_index);
        let mut thread = PlannedThread::from_export(
            activity,
            title,
            title_fallback,
            &["conversationId", "conversation_id", "id"],
            &["conversationUrl", "url", "titleUrl"],
        );
        if thread.id.is_none() {
            thread.id = thread
                .url
                .as_deref()
                .and_then(|url| url.strip_prefix("https://gemini.google.com/app/"))
                .and_then(|path| path.split(['/', '?', '#']).next())
                .filter(|id| !id.is_empty())
                .map(str::to_owned);
        }
        threads.push(thread);
        parse_activity(
            activity,
            activity_index,
            &mut entries,
            &mut skipped,
            previous,
        );
    }
    Ok(plan_entries(entries, skipped, threads, zone))
}

fn load_activities(path: &Path) -> Result<Value, SourceError> {
    match source_path_kind(path)? {
        SourcePathKind::File if has_extension(path, "zip") => {
            for activity_path in ACTIVITY_PATHS {
                match read_zip_json(path, activity_path, "Gemini activities") {
                    Ok(value) => return Ok(value),
                    Err(SourceError::ArchiveMemberMissing { .. }) => {}
                    Err(error) => return Err(error),
                }
            }
            Err(SourceError::ArchiveMemberMissing {
                path: path.to_owned(),
                member: ACTIVITY_PATHS[0],
            })
        }
        SourcePathKind::File if has_extension(path, "json") => {
            read_json_file(path, "Gemini activities")
        }
        SourcePathKind::Directory => {
            if let Some(candidate) = activity_file(path) {
                return read_json_file(&candidate, "Gemini activities");
            }
            Err(SourceError::ArchiveMemberMissing {
                path: path.to_owned(),
                member: ACTIVITY_PATHS[0],
            })
        }
        SourcePathKind::File | SourcePathKind::Other => Err(SourceError::UnsupportedExtension {
            path: path.to_owned(),
        }),
    }
}

/// The export member the folder reader consumes.
fn activity_file(path: &Path) -> Option<std::path::PathBuf> {
    ACTIVITY_PATHS
        .iter()
        .copied()
        .chain(["MyActivity.json"])
        .map(|name| path.join(name))
        .find(|path| path.is_file())
}

fn parse_activity(
    activity: &Value,
    activity_index: usize,
    entries: &mut Vec<ParsedEntry>,
    skipped: &mut Vec<SkippedEntry>,
    previous: &mut std::collections::BTreeMap<usize, String>,
) {
    let Some(activity) = activity.as_object() else {
        skip_activity(skipped, activity_index, SkipReason::NoActivityContent);
        return;
    };
    let prompt = prompt(activity);
    let (response, old) = response(activity);
    if response != old {
        previous.insert(activity_index, old);
    }
    if prompt.is_empty() && response.is_empty() {
        skip_activity(skipped, activity_index, SkipReason::NoActivityContent);
        return;
    }
    let Some(time) = activity
        .get("time")
        .and_then(Value::as_str)
        .filter(|time| !time.is_empty())
    else {
        skip_activity(
            skipped,
            activity_index,
            SkipReason::MissingActivityTimestamp,
        );
        return;
    };
    let Some(timestamp) = parse_iso_utc(&time.replace('Z', "+00:00")) else {
        skip_activity(
            skipped,
            activity_index,
            SkipReason::InvalidActivityTimestamp,
        );
        return;
    };
    if !prompt.is_empty() {
        entries.push(ParsedEntry {
            sent_at: None,
            timestamp,
            speaker: "Human".to_owned(),
            text: prompt,
            model_slug: None,
            thread: activity_index,
        });
    }
    if !response.is_empty() {
        entries.push(ParsedEntry {
            sent_at: None,
            timestamp,
            speaker: "Assistant".to_owned(),
            text: response,
            model_slug: None,
            thread: activity_index,
        });
    }
}

/// An activity is its own thread, titled by the start of its prompt.
fn activity_title(activity: &Value, index: usize) -> (String, Option<ThreadTitleFallback>) {
    let title = activity
        .as_object()
        .map(prompt)
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect::<String>();
    if title.trim().is_empty() {
        (
            format!("Activity {}", index + 1),
            Some(ThreadTitleFallback::Activity(index + 1)),
        )
    } else {
        (title, None)
    }
}

fn prompt(activity: &Map<String, Value>) -> String {
    activity
        .get("subtitles")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .find_map(|subtitle| {
            subtitle
                .get("value")
                .or_else(|| subtitle.get("name"))
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_default()
        .to_owned()
}

fn response(activity: &Map<String, Value>) -> (String, String) {
    let Some(items) = activity.get("safeHtmlItem").and_then(Value::as_array) else {
        return Default::default();
    };
    for item in items {
        let Some(html) = item
            .as_object()
            .and_then(|item| item.get("html"))
            .and_then(Value::as_str)
            .filter(|html| !html.is_empty())
        else {
            continue;
        };
        return strip_html(html);
    }
    Default::default()
}

fn strip_html(html: &str) -> (String, String) {
    let mut old = String::new();
    let mut output = String::new();
    let mut tag = None;
    let mut breaks = 0;
    let mut pre = false;
    let mut starts_pre = false;
    for (i, ch) in html.char_indices() {
        match ch {
            '<' => tag = Some(i + 1),
            '>' => {
                if let Some(start) = tag.take() {
                    let name = html[start..i]
                        .trim()
                        .trim_matches('/')
                        .split_whitespace()
                        .next()
                        .unwrap_or_default();
                    match name.to_ascii_lowercase().as_str() {
                        "pre" => {
                            pre = !html[start..i].trim_start().starts_with('/');
                            if pre && output.trim().is_empty() {
                                starts_pre = true;
                            }
                            breaks = 2;
                        }
                        "p" | "div" | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                            breaks = 2
                        }
                        "br" => breaks = (breaks + 1).min(2),
                        "li" | "tr" => breaks = breaks.max(1),
                        _ => {}
                    }
                }
            }
            _ if tag.is_none() => {
                old.push(ch);
                if breaks > 0 {
                    if !pre && ch.is_whitespace() {
                        continue;
                    }
                    output.truncate(output.trim_end().len());
                    if !output.is_empty() {
                        output.push_str(if breaks == 2 { "\n\n" } else { "\n" });
                    }
                    breaks = 0;
                }
                output.push(ch);
            }
            _ => {}
        }
    }
    let text = unescape_html(&output);
    (
        if starts_pre {
            text.trim_matches(['\r', '\n'])
        } else {
            text.trim()
        }
        .to_owned(),
        unescape_html(&old).trim().to_owned(),
    )
}

pub(crate) fn unescape_html(input: &str) -> String {
    let mut output = String::new();
    let mut remaining = input;
    while let Some(start) = remaining.find('&') {
        output.push_str(&remaining[..start]);
        let candidate = &remaining[start + 1..];
        let Some(end) = candidate.find(';') else {
            output.push_str(&remaining[start..]);
            return output;
        };
        let entity = &candidate[..end];
        if let Some(value) = decode_entity(entity) {
            output.push(value);
        } else {
            output.push('&');
            output.push_str(entity);
            output.push(';');
        }
        remaining = &candidate[end + 1..];
    }
    output.push_str(remaining);
    output
}

fn decode_entity(entity: &str) -> Option<char> {
    match entity {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        "copy" => Some('©'),
        "reg" => Some('®'),
        "trade" => Some('™'),
        "ndash" => Some('–'),
        "mdash" => Some('—'),
        "hellip" => Some('…'),
        "laquo" => Some('«'),
        "raquo" => Some('»'),
        "lsquo" => Some('‘'),
        "rsquo" => Some('’'),
        "ldquo" => Some('“'),
        "rdquo" => Some('”'),
        _ => decode_numeric_entity(entity),
    }
}

fn decode_numeric_entity(entity: &str) -> Option<char> {
    let decimal = entity.strip_prefix('#')?;
    let value = if let Some(hexadecimal) = decimal
        .strip_prefix('x')
        .or_else(|| decimal.strip_prefix('X'))
    {
        u32::from_str_radix(hexadecimal, 16).ok()?
    } else {
        decimal.parse::<u32>().ok()?
    };
    char::from_u32(value)
}

fn skip_activity(skipped: &mut Vec<SkippedEntry>, activity_index: usize, reason: SkipReason) {
    skipped.push(SkippedEntry {
        locator: SkipLocator::Activity { activity_index },
        reason,
    });
}

#[test]
fn import_choices_paragraphs() {
    assert_eq!(
        strip_html("<pre>if ok:<br>    work()</pre>").0,
        "if ok:\n    work()"
    );
    assert_eq!(
        strip_html("<p>First <b>word</b></p><p>Next<br/>line</p>").0,
        "First word\n\nNext\nline"
    );
}

#[cfg(feature = "full-tests")]
#[test]
fn import_choices_repeat_expanded_export() {
    use crate::save::{render, write_rendered};
    use solstone_core_import::RegistrySource;
    let tree = tempfile::tempdir().unwrap();
    let source = tree.path().join("MyActivity.json");
    let journal = tree.path().join("journal");
    let save = |html: &str, title: &str| {
        let data = serde_json::json!([{"header":"Gemini Apps","subtitles":[{"value":title}],"time":"2026-01-01T12:00:00Z","id":"chat1","safeHtmlItem":[{"html":html}]}]);
        std::fs::write(&source, data.to_string()).unwrap();
        let rendered = render(RegistrySource::Gemini, &source, "id", &TimeZone::UTC, None)
            .unwrap()
            .unwrap();
        let file = &rendered.files[0];
        let path = journal
            .join("chronicle")
            .join(&file.day)
            .join(rendered.stream())
            .join(&file.segment)
            .join(&file.name);
        assert!(
            write_rendered(&journal, Some("20260101_000000"), &rendered)
                .error
                .is_none()
        );
        std::fs::read_to_string(path).unwrap()
    };
    save("FirstSecond", "Prompted Older");
    let expanded = save("<p>First</p><p>Second</p>", "Prompted Newer");
    assert!(!expanded.contains("FirstSecond"), "{expanded}");
    assert_eq!(expanded.matches("First").count(), 1);
    assert!(expanded.contains("Older") && expanded.contains("Newer"));
    assert_eq!(
        save("<p>First</p><p>Second</p>", "Prompted Newer"),
        expanded
    );
    assert_eq!(
        save("<p>First</p><p>Edited</p>", "Prompted Newer")
            .matches("First")
            .count(),
        2
    );
}
