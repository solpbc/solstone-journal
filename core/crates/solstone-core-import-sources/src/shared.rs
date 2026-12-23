// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared read-only import planning types and local-day windowing.

use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use zip::ZipArchive;

/// A complete read-only import plan.
#[derive(Debug, Eq, PartialEq)]
pub struct ImportPlan {
    pub segments: Vec<PlannedSegment>,
    pub affected_days: Vec<String>,
    pub item_count: u64,
    pub date_range: (String, String),
    pub skipped: Vec<SkippedEntry>,
    /// Source reference for each conversation, indexed by [`PlannedEntry::thread`].
    pub threads: Vec<PlannedThread>,
}

/// How a conversation title was synthesized when the export carried none.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThreadTitleFallback {
    Conversation(usize),
    Activity(usize),
}

/// The title and source locator for a conversation in an export.
#[derive(Debug, Eq, PartialEq)]
pub struct PlannedThread {
    pub title: String,
    pub title_fallback: Option<ThreadTitleFallback>,
    pub id: Option<String>,
    pub url: Option<String>,
}

impl PlannedThread {
    pub(crate) fn from_export(
        export: &Value,
        title: String,
        title_fallback: Option<ThreadTitleFallback>,
        id_fields: &[&str],
        url_fields: &[&str],
    ) -> Self {
        let first = |keys: &[&str]| {
            keys.iter()
                .filter_map(|key| export.get(key).and_then(Value::as_str))
                .map(str::trim)
                .find(|value| !value.is_empty())
                .map(str::to_owned)
        };
        Self {
            title,
            title_fallback,
            id: first(id_fields),
            url: first(url_fields),
        }
    }
}

/// One five-minute segment on the owner's local day.
#[derive(Debug, Eq, PartialEq)]
pub struct PlannedSegment {
    pub day: String,
    pub segment_key: String,
    pub model_slug: Option<String>,
    pub entries: Vec<PlannedEntry>,
}

/// One rendered entry in a planned segment.
#[derive(Debug, Eq, PartialEq)]
pub struct PlannedEntry {
    /// The provider identified the send time of this individual message.
    pub sent_at: Option<Timestamp>,
    pub start: String,
    pub speaker: String,
    pub text: String,
    /// The conversation this entry came from.
    pub thread: usize,
    pub source_ms: i64,
}

/// A source-local locator for an entry that was not planned.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SkipLocator {
    Conversation {
        conversation_index: usize,
        message_index: Option<usize>,
    },
    Activity {
        activity_index: usize,
    },
    ClippingBlock {
        clipping_block_index: usize,
    },
}

/// A non-fatal reason an otherwise valid source entry could not be imported.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SkipReason {
    EmptyConversation,
    EmptyMessageText,
    NoUsableTimestamp,
    NoImportableConversationContent,
    MissingConversationMapping,
    InvalidConversationPath,
    UnsupportedMessageRole,
    EmptyMessageContent,
    InvalidMessageTimestamp,
    NoActivityContent,
    MissingActivityTimestamp,
    InvalidActivityTimestamp,
    InsufficientClippingLines,
    EmptyClippingTitle,
    InvalidClippingDate,
    EmptyBookmark,
}

/// A non-fatal source entry that was skipped by the parser.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SkippedEntry {
    pub locator: SkipLocator,
    pub reason: SkipReason,
}

/// Named failures at the source boundary.
#[derive(Debug)]
pub enum SourceError {
    Io {
        path: PathBuf,
        operation: &'static str,
        source: std::io::Error,
    },
    UnsupportedPathKind {
        path: PathBuf,
    },
    UnsupportedExtension {
        path: PathBuf,
    },
    ArchiveOpen {
        path: PathBuf,
        message: String,
    },
    ArchiveMemberMissing {
        path: PathBuf,
        member: &'static str,
    },
    ArchiveMemberRead {
        path: PathBuf,
        member: &'static str,
        message: String,
    },
    InvalidJson {
        path: PathBuf,
        context: &'static str,
        message: String,
    },
    InvalidJsonShape {
        path: PathBuf,
        context: &'static str,
    },
    TextDecode {
        path: PathBuf,
        message: String,
    },
}

impl fmt::Display for SourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io {
                path, operation, ..
            } => write!(formatter, "could not {operation}: {}", path.display()),
            Self::UnsupportedPathKind { path } => {
                write!(
                    formatter,
                    "unsupported source path kind: {}",
                    path.display()
                )
            }
            Self::UnsupportedExtension { path } => {
                write!(
                    formatter,
                    "unsupported source extension: {}",
                    path.display()
                )
            }
            Self::ArchiveOpen { path, message } => {
                write!(
                    formatter,
                    "could not open archive {}: {message}",
                    path.display()
                )
            }
            Self::ArchiveMemberMissing { path, member } => write!(
                formatter,
                "archive member {member} is missing from {}",
                path.display()
            ),
            Self::ArchiveMemberRead {
                path,
                member,
                message,
            } => write!(
                formatter,
                "could not read archive member {member} from {}: {message}",
                path.display()
            ),
            Self::InvalidJson {
                path,
                context,
                message,
            } => write!(
                formatter,
                "invalid JSON for {context} in {}: {message}",
                path.display()
            ),
            Self::InvalidJsonShape { path, context, .. } => write!(
                formatter,
                "invalid JSON shape for {context} in {}",
                path.display()
            ),
            Self::TextDecode { path, message } => {
                write!(
                    formatter,
                    "could not decode text source {}: {message}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for SourceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

pub(crate) struct ParsedEntry {
    pub sent_at: Option<Timestamp>,
    pub timestamp: Timestamp,
    pub speaker: String,
    pub text: String,
    pub model_slug: Option<String>,
    pub thread: usize,
}

#[derive(Eq, PartialEq)]
pub(crate) enum SourcePathKind {
    File,
    Directory,
    Other,
}

pub(crate) fn plan_entries(
    entries: Vec<ParsedEntry>,
    skipped: Vec<SkippedEntry>,
    threads: Vec<PlannedThread>,
    zone: &TimeZone,
) -> ImportPlan {
    let item_count = u64::try_from(entries.len()).unwrap_or(u64::MAX);
    let windows = window(
        entries
            .into_iter()
            .map(|entry| (entry.timestamp, entry))
            .collect(),
        zone,
    );
    let date_range = match (windows.first(), windows.last()) {
        (Some(first), Some(last)) => (first.day.clone(), last.day.clone()),
        _ => (String::new(), String::new()),
    };
    let segments = windows
        .into_iter()
        .map(|window| {
            let model_slug = window
                .items
                .iter()
                .find_map(|(_, entry)| entry.model_slug.clone());
            PlannedSegment {
                entries: window
                    .items
                    .into_iter()
                    .map(|(timestamp, entry)| PlannedEntry {
                        sent_at: entry.sent_at,
                        start: clock_offset(timestamp - window.start),
                        speaker: entry.speaker,
                        text: entry.text,
                        thread: entry.thread,
                        source_ms: epoch_millisecond(timestamp),
                    })
                    .collect(),
                day: window.day,
                segment_key: window.segment_key,
                model_slug,
            }
        })
        .collect::<Vec<_>>();
    let mut affected_days = segments
        .iter()
        .map(|segment| segment.day.clone())
        .collect::<Vec<_>>();
    affected_days.sort();
    affected_days.dedup();
    ImportPlan {
        segments,
        affected_days,
        item_count,
        date_range,
        skipped,
        threads,
    }
}

/// Items that share one five-minute segment of one local day.
pub(crate) struct Window<T> {
    pub day: String,
    pub segment_key: String,
    pub start: Timestamp,
    pub items: Vec<(Timestamp, T)>,
}

pub(crate) const WINDOW_SECONDS: i64 = 300;

/// Group timestamped items into five-minute segments of the owner's local days.
///
/// A window opens at its first item and closes when an item falls on another
/// local day or five minutes or more after that first item. A repeated owner
/// wall clock in the same render keeps its HHMMSS and steps the segment length.
/// Length is not an occurrence: readers use explicit source_ms when present,
/// and otherwise hour/minute/second plus start, while clamped_segment_end_seconds
/// only bounds the segment end.
pub(crate) fn window<T>(items: Vec<(Timestamp, T)>, zone: &TimeZone) -> Vec<Window<T>> {
    windows(items, zone, false)
}

/// Windows as [`window`] makes them, each also closed where the zone's offset
/// changes, so every time in one window reads in a single offset. A window
/// with no offset change inside it keeps the same key.
pub(crate) fn window_by_offset<T>(items: Vec<(Timestamp, T)>, zone: &TimeZone) -> Vec<Window<T>> {
    windows(items, zone, true)
}

fn windows<T>(mut items: Vec<(Timestamp, T)>, zone: &TimeZone, by_offset: bool) -> Vec<Window<T>> {
    let offset = |timestamp: Timestamp| zone.to_offset(timestamp);
    items.sort_by_key(|(timestamp, _)| *timestamp);
    let mut windows: Vec<Window<T>> = Vec::new();
    for (timestamp, item) in items {
        let day = day_key(timestamp, zone);
        let open = windows.last_mut().filter(|window| {
            window.day == day
                && (timestamp - window.start).as_secs() < WINDOW_SECONDS
                && (!by_offset || offset(timestamp) == offset(window.start))
        });
        match open {
            Some(window) => window.items.push((timestamp, item)),
            None => windows.push(Window {
                segment_key: format!(
                    "{}_{WINDOW_SECONDS}",
                    timestamp.to_zoned_datetime(zone.clone()).strftime("%H%M%S")
                ),
                day,
                start: timestamp,
                items: vec![(timestamp, item)],
            }),
        }
    }
    let mut counts: HashMap<(String, String), usize> = HashMap::new();
    for window in &mut windows {
        let wall_hhmmss = window
            .start
            .to_zoned_datetime(zone.clone())
            .strftime("%H%M%S")
            .to_string();
        let key = (window.day.clone(), wall_hhmmss.clone());
        let count = counts.entry(key).or_insert(0);
        if *count > 0 {
            window.segment_key = format!("{wall_hhmmss}_{}", WINDOW_SECONDS + *count as i64);
        }
        *count += 1;
    }
    windows
}

pub(crate) fn clock_offset(offset: SignedDuration) -> String {
    let offset = offset.as_secs().max(0);
    format!(
        "{:02}:{:02}:{:02}",
        offset / 3600,
        (offset % 3600) / 60,
        offset % 60
    )
}

pub(crate) fn day_key(timestamp: Timestamp, zone: &TimeZone) -> String {
    solstone_core_time::day_key(timestamp.to_zoned_datetime(zone.clone()).date())
}

/// Whether an entry at `memory` belongs in the window its segment already covers.
pub(crate) fn same_window(day: &str, segment: &str, memory: Timestamp, zone: &TimeZone) -> bool {
    let local = memory.to_zoned_datetime(zone.clone());
    let at =
        i64::from(local.hour()) * 3600 + i64::from(local.minute()) * 60 + i64::from(local.second());
    solstone_core_time::day_key(local.date()) == day
        && solstone_core_format::segment::segment_start_and_length(segment)
            .and_then(|(start, _)| i64::try_from(start).ok())
            .is_some_and(|start| (start..start + WINDOW_SECONDS).contains(&at))
}

/// Whole seconds since 1970-01-01T00:00:00Z, rounded towards the past.
pub(crate) fn epoch_second(instant: Timestamp) -> i64 {
    instant.as_second() - i64::from(instant.subsec_nanosecond() < 0)
}

/// Whole milliseconds since 1970-01-01T00:00:00Z, rounded towards the past.
pub(crate) fn epoch_millisecond(instant: Timestamp) -> i64 {
    instant.as_millisecond() - i64::from(instant.as_nanosecond() % 1_000_000 < 0)
}

pub(crate) fn source_io(
    path: &Path,
    operation: &'static str,
    source: std::io::Error,
) -> SourceError {
    SourceError::Io {
        path: path.to_owned(),
        operation,
        source,
    }
}

pub(crate) fn source_path_kind(path: &Path) -> Result<SourcePathKind, SourceError> {
    let metadata = path
        .metadata()
        .map_err(|error| source_io(path, "inspect source", error))?;
    if metadata.is_file() {
        Ok(SourcePathKind::File)
    } else if metadata.is_dir() {
        Ok(SourcePathKind::Directory)
    } else {
        Ok(SourcePathKind::Other)
    }
}

pub(crate) fn skip_conversation(
    skipped: &mut Vec<SkippedEntry>,
    conversation_index: usize,
    reason: SkipReason,
) {
    skipped.push(SkippedEntry {
        locator: SkipLocator::Conversation {
            conversation_index,
            message_index: None,
        },
        reason,
    });
}

pub(crate) fn skip_message(
    skipped: &mut Vec<SkippedEntry>,
    conversation_index: usize,
    message_index: usize,
    reason: SkipReason,
) {
    skipped.push(SkippedEntry {
        locator: SkipLocator::Conversation {
            conversation_index,
            message_index: Some(message_index),
        },
        reason,
    });
}

/// Open an installed file only to set its modified time.
///
/// Windows refuses `SetFileTime` on a read-only handle (access denied), so a
/// plain `File::open` there fails every install that keeps the source's time.
/// Ask for `FILE_WRITE_ATTRIBUTES` alone: it changes no content and opens no
/// write stream. Elsewhere a read-only handle is enough.
pub(crate) fn open_to_set_times(path: &Path) -> std::io::Result<File> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
        std::fs::OpenOptions::new()
            .access_mode(FILE_WRITE_ATTRIBUTES)
            .open(path)
    }
    #[cfg(not(windows))]
    {
        File::open(path)
    }
}

pub(crate) fn read_json_file(path: &Path, context: &'static str) -> Result<Value, SourceError> {
    let bytes = std::fs::read(path).map_err(|error| source_io(path, "read source", error))?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidJson {
        path: path.to_owned(),
        context,
        message: error.to_string(),
    })
}

pub(crate) fn read_zip_json(
    path: &Path,
    member: &'static str,
    context: &'static str,
) -> Result<Value, SourceError> {
    let bytes =
        read_zip_member(path, member)?.ok_or_else(|| SourceError::ArchiveMemberMissing {
            path: path.to_owned(),
            member,
        })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidJson {
        path: path.to_owned(),
        context,
        message: error.to_string(),
    })
}

pub(crate) fn read_zip_member(
    path: &Path,
    member: &'static str,
) -> Result<Option<Vec<u8>>, SourceError> {
    let file = File::open(path).map_err(|error| source_io(path, "open source", error))?;
    let archive = ZipArchive::new(file).map_err(|error| SourceError::ArchiveOpen {
        path: path.to_owned(),
        message: error.to_string(),
    })?;
    let (mut archive, names) =
        crate::zip_names::prove_open_zip(archive).map_err(|failure| SourceError::ArchiveOpen {
            path: path.to_owned(),
            message: failure.to_string(),
        })?;
    let Some(index) = names.iter().position(|name| name == member) else {
        return Ok(None);
    };
    let mut entry = archive
        .by_index(index)
        .map_err(|error| SourceError::ArchiveMemberRead {
            path: path.to_owned(),
            member,
            message: error.to_string(),
        })?;
    let mut bytes = Vec::new();
    entry
        .read_to_end(&mut bytes)
        .map_err(|error| SourceError::ArchiveMemberRead {
            path: path.to_owned(),
            member,
            message: error.to_string(),
        })?;
    Ok(Some(bytes))
}

pub(crate) fn parse_iso_utc(value: &str) -> Option<Timestamp> {
    solstone_core_time::parse_rfc3339(value)
        .map(|timestamp| timestamp.timestamp())
        .ok()
        .or_else(|| {
            DateTime::strptime("%Y-%m-%dT%H:%M:%S%.f", value)
                .or_else(|_| DateTime::strptime("%Y-%m-%d %H:%M:%S%.f", value))
                .ok()
                .and_then(|timestamp| jiff::tz::Offset::UTC.to_timestamp(timestamp).ok())
        })
}

pub(crate) fn has_extension(path: &Path, expected: &str) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(expected))
}

#[cfg(all(test, windows))]
mod windows_set_times_tests {
    use std::fs::{self, File};
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn an_installed_file_keeps_the_source_time() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("original.pdf");
        fs::write(&path, b"%PDF-1.4").unwrap();
        let modified = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

        // The control: a read-only handle cannot set the time on Windows.
        assert!(
            File::open(&path)
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(modified))
                .is_err()
        );

        super::open_to_set_times(&path)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(modified))
            .unwrap();
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), modified);
        assert_eq!(fs::read(&path).unwrap(), b"%PDF-1.4");
    }
}

#[cfg(test)]
mod zip2_name_tests {
    use super::*;
    use crate::zip_names::fixtures::{ascii, colliding};

    #[test]
    fn read_zip_member_refuses_collision_and_returns_none_only_for_proved_absence() {
        let dir = tempfile::tempdir().unwrap();
        let ok = dir.path().join("ok.zip");
        std::fs::write(
            &ok,
            crate::zip_names::fixtures::build_zip(&[ascii("conversations.json", b"[]")]),
        )
        .unwrap();
        assert_eq!(
            read_zip_member(&ok, "conversations.json").unwrap(),
            Some(b"[]".to_vec())
        );
        assert_eq!(read_zip_member(&ok, "missing.json").unwrap(), None);

        let bad = dir.path().join("bad.zip");
        std::fs::write(&bad, colliding("conversations.json", b"[]")).unwrap();
        assert!(matches!(
            read_zip_member(&bad, "conversations.json"),
            Err(SourceError::ArchiveOpen { .. })
        ));
    }
}
