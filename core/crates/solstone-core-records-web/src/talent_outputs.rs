// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_convey_http::window_catalog::{list as sentence_list, strings, text};
use solstone_core_journal_io::{
    DEFAULT_STREAM, PathError, PathOrDay, Segment, StreamLocation, contained_path, iter_segments,
    iter_stream_segments, segment_origin,
};

pub fn list(
    journal_root: &Path,
    day: &str,
    segment: Option<&str>,
    stream: Option<&str>,
    locale: &str,
) -> Result<Value, Refusal> {
    validate_day(day, locale).map_err(Refusal::Invalid)?;
    if let Some(segment) = segment {
        let folder = segment_folder(journal_root, day, segment, stream, locale)?;
        return Ok(json!({
            "day": day,
            "segment": segment,
            "outputs": folder.map_or_else(Vec::new, |folder| records(&folder.join("talents"))),
        }));
    }
    let day_dir = journal_root.join("chronicle").join(day);
    let segments = iter_segments(journal_root, PathOrDay::Day(day))
        .map_err(|error| Refusal::Invalid(error.to_string()))?
        .into_iter()
        .map(|segment| {
            let identity = segment
                .record_identity()
                .map_err(|error| Refusal::Invalid(error.to_string()))?;
            Ok(json!({
                "stream": identity.stream,
                "segment": identity.key,
                "outputs": records(&segment.path().join("talents")),
            }))
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(json!({
        "day": day,
        "daily": records(&day_dir.join("talents")),
        "segments": segments,
    }))
}

pub fn find(
    journal_root: &Path,
    agent: &str,
    day: &str,
    segment: Option<&str>,
    stream: Option<&str>,
    locale: &str,
) -> Result<String, Refusal> {
    validate_day(day, locale).map_err(Refusal::Invalid)?;
    validate_agent(agent, locale).map_err(Refusal::Invalid)?;
    let folder = if let Some(segment) = segment {
        segment_folder(journal_root, day, segment, stream, locale)?.ok_or(Refusal::NotFound)?
    } else {
        journal_root.join("chronicle").join(day)
    };
    let talents = folder.join("talents");
    let candidates: &[&str] = if segment.is_none() && agent == "briefing" {
        &["briefing", "morning_briefing"]
    } else {
        std::slice::from_ref(&agent)
    };
    for name in candidates {
        for extension in [".md", ".json", ".jsonl"] {
            let candidate = talents.join(format!("{name}{extension}"));
            if candidate.is_file() {
                return Ok(candidate
                    .strip_prefix(journal_root.join("chronicle"))
                    .expect("talent output is beneath chronicle")
                    .to_string_lossy()
                    .replace('\\', "/"));
            }
        }
    }
    Err(Refusal::NotFound)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Invalid(String),
    /// The segment's folder resolves outside the journal.
    Outside(String),
    NotFound,
    Unreadable(String),
}

/// `DAY/FOLDER` or `DAY/STREAM/FOLDER`, wherever the journal itself lives.
fn origin(journal_root: &Path, segment: &Segment) -> String {
    let path = segment.path();
    segment_origin(path.strip_prefix(journal_root).unwrap_or(path))
}

/// Names the folders, and the streams to choose from when a stream can settle it.
fn several(journal_root: &Path, found: &[Segment], segment: &str, locale: &str) -> String {
    let folders = found
        .iter()
        .map(|found| origin(journal_root, found))
        .collect::<Vec<_>>();
    let folders = sentence_list(locale, &folders);
    let streams = found
        .iter()
        .map(|found| match found.stream() {
            StreamLocation::Direct => DEFAULT_STREAM.into(),
            StreamLocation::Named(name) => name.to_string_lossy(),
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if streams.len() == 1 {
        return strings(
            locale,
            "journal.window.search.response.segment.several.folders",
            [("segment", segment), ("folders", &folders)],
        );
    }
    strings(
        locale,
        "journal.window.search.response.segment.several.streams",
        [
            ("segment", segment),
            ("folders", &folders),
            ("streams", &sentence_list(locale, &streams)),
        ],
    )
}

/// The one segment folder `segment` names on `day`, or in `stream` when given.
///
/// A key can name several: one per stream, and in one stream every folder that
/// begins with it (`090000_300_summary`). Several are refused rather than guessed
/// between. So is a search that couldn't read everything: the folder it missed
/// could be another match.
fn segment_folder(
    journal_root: &Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
    locale: &str,
) -> Result<Option<PathBuf>, Refusal> {
    validate_segment(segment, locale).map_err(Refusal::Invalid)?;
    let mut found = match stream {
        Some(stream) => iter_stream_segments(journal_root, day, stream),
        None => iter_segments(journal_root, PathOrDay::Day(day)),
    }
    .map_err(|error| match error {
        PathError::Escape(_) => Refusal::Invalid(text(
            locale,
            "journal.window.transcripts.response.error.that.segment.or.stream.couldn.t",
        )),
        error => Refusal::Unreadable(error.to_string()),
    })?;
    found.retain(|found| found.key() == segment);
    let [only] = found.as_slice() else {
        if found.is_empty() {
            return Ok(None);
        }
        return Err(Refusal::Invalid(several(
            journal_root,
            &found,
            segment,
            locale,
        )));
    };
    only.record_identity()
        .map_err(|error| Refusal::Unreadable(error.to_string()))?;
    match contained_path(
        journal_root,
        &format!("chronicle/{}", origin(journal_root, only)),
    ) {
        Ok(_) => Ok(Some(only.path().to_path_buf())),
        Err(error @ PathError::Escape(_)) => Err(Refusal::Outside(error.to_string())),
        Err(error) => Err(Refusal::Unreadable(error.to_string())),
    }
}

fn records(directory: &Path) -> Vec<Value> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut entries = entries.filter_map(Result::ok).collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.file_name());
    let mut records = Vec::new();
    for entry in entries {
        let entry_name = entry.file_name();
        let path = entry.path();
        if path.is_file() {
            if let Some(record) = record(&path, entry_name.to_string_lossy().into_owned()) {
                records.push(record);
            }
            continue;
        }
        if !path.is_dir() {
            continue;
        }
        let Ok(children) = fs::read_dir(&path) else {
            continue;
        };
        let mut children = children.filter_map(Result::ok).collect::<Vec<_>>();
        children.sort_by_key(|child| child.file_name());
        for child in children {
            let child_path = child.path();
            let name = format!(
                "{}/{}",
                entry_name.to_string_lossy(),
                child.file_name().to_string_lossy()
            );
            if let Some(record) = record(&child_path, name) {
                records.push(record);
            }
        }
    }
    records
}

fn record(path: &Path, name: impl Into<String>) -> Option<Value> {
    let extension = path.extension()?.to_str()?;
    if !path.is_file() || !matches!(extension, "md" | "json" | "jsonl") {
        return None;
    }
    Some(json!({
        "name": name.into(),
        "bytes": path.metadata().ok()?.len(),
    }))
}

fn validate_day(day: &str, locale: &str) -> Result<(), String> {
    if day.len() == 8 && day.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(())
    } else {
        Err(text(locale, "journal.window.search.response.day.format"))
    }
}

fn validate_segment(segment: &str, locale: &str) -> Result<(), String> {
    if solstone_core_journal_io::is_segment_key(segment) {
        Ok(())
    } else {
        Err(text(
            locale,
            "journal.window.search.response.segment.invalid",
        ))
    }
}

fn validate_agent(agent: &str, locale: &str) -> Result<(), String> {
    if agent.is_empty()
        || agent.contains(['/', '\\'])
        || std::path::Path::new(agent)
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        Err(text(locale, "journal.window.search.response.agent.name"))
    } else {
        Ok(())
    }
}
