// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What one watched-folder window says, in as few rows as it can.
//!
//! [`folder_rows`] turns a window's events into rows: one file, or one group of
//! files that had the same thing happen in the same place. The owner's card and
//! the text search reads both draw these rows, so they always agree.
//!
//! A file whose contents landed keeps a row of its own. Every other path gets
//! one say per window, however many events it had.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::folder::{FolderEventKind, StoredFolderEvent};

/// Groups up to this size show each name with its size and origin.
pub const DETAILED_NAMES: usize = 8;

/// Groups up to this size keep every name in the text search reads.
pub const SEARCHABLE_NAMES: usize = 64;

/// Most subfolders a large group names.
const NAMED_SUBFOLDERS: usize = 6;

/// Most origin domains a group names.
const NAMED_ORIGINS: usize = 3;

/// Renames that change the file name are listed one by one up to this many.
const SINGLE_RENAMES: usize = 3;

/// A file seen this long after its own date was already there.
const ALREADY_THERE_GAP_MS: i64 = 24 * 60 * 60 * 1_000;

/// What happened to a row's files.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderVerb {
    Added,
    /// Already in the folder when the owner connected it, so its date is when
    /// it was last changed and nothing says when it arrived.
    LastChanged,
    Edited,
    /// A document or transcript that came in again with new contents.
    Revised,
    Renamed,
    /// Renamed into another folder under the same name.
    Moved,
    Removed,
}

impl FolderVerb {
    /// The word this verb starts a line of search text with.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::LastChanged => "last changed",
            Self::Edited | Self::Revised => "edited",
            Self::Renamed => "renamed",
            Self::Moved => "moved",
            Self::Removed => "removed",
        }
    }
}

/// One file in a row.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct FolderMember {
    /// Which of the window's events tells this file's story.
    pub event: usize,
    /// The last size any of its events gave.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// How many of a group's files sit under one subfolder.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct FolderCount {
    pub name: String,
    pub count: usize,
}

/// What a group's files have in common.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct FolderGroup {
    /// The deepest folder holding them all; empty for the top of the folder.
    pub folder: String,
    /// Where moved files came from; empty for the top of the folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_folder: Option<String>,
    /// Up to two extensions that cover most of the files.
    pub extensions: Vec<String>,
    /// Whether every file has the one extension.
    pub one_extension: bool,
    /// Where the files were downloaded from, when every one says and it is a
    /// few places.
    pub origins: Vec<String>,
    /// The app that downloaded them, when they share one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    /// Subfolder counts, for a group too large to name every file.
    pub subfolders: Vec<FolderCount>,
    pub more_subfolders: usize,
}

/// One row: a single file, or a group when `group` is set.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct FolderRow {
    pub verb: FolderVerb,
    /// Offset of the row's first event from the start of the window.
    pub offset_ms: i64,
    pub size: Option<u64>,
    pub members: Vec<FolderMember>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<FolderGroup>,
}

/// One path's part in the window.
struct Told<'a> {
    verb: FolderVerb,
    event: usize,
    path: &'a str,
    previous: Option<&'a str>,
    offset_ms: i64,
    size: Option<u64>,
}

/// Whether an added file was in the folder before the owner connected it.
///
/// The app says so when it knows. A line without that is judged by how long
/// after the file's own date the app saw it. A record stored before either was
/// kept is judged by whether its time is the file's own date.
fn was_already_there(event: &StoredFolderEvent) -> bool {
    if let Some(known) = event.already_there {
        return known;
    }
    match event.observed_at_ms {
        Some(observed) => observed.saturating_sub(event.at_ms) > ALREADY_THERE_GAP_MS,
        None => event.modified_at_ms == Some(event.at_ms),
    }
}

fn verb_of(event: &StoredFolderEvent) -> FolderVerb {
    match event.event {
        FolderEventKind::Added if was_already_there(event) => FolderVerb::LastChanged,
        FolderEventKind::Added => FolderVerb::Added,
        FolderEventKind::Changed => match event.kind.as_deref() {
            Some("documents" | "transcripts") => FolderVerb::Revised,
            _ => FolderVerb::Edited,
        },
        FolderEventKind::Renamed => match event.previous_path.as_deref() {
            Some(previous) if base(previous) == base(&event.path) => FolderVerb::Moved,
            _ => FolderVerb::Renamed,
        },
        FolderEventKind::Removed => FolderVerb::Removed,
    }
}

/// How many different files the window names, and how many of them came in with
/// their contents.
#[must_use]
pub fn folder_file_counts(events: &[StoredFolderEvent]) -> (usize, usize) {
    let mut files: BTreeMap<&str, bool> = BTreeMap::new();
    for event in events {
        *files.entry(&event.path).or_default() |= event.landed_file.is_some();
    }
    let landed = files.values().filter(|landed| **landed).count();
    (files.len(), landed)
}

/// The window's rows, in the order they began.
///
/// `events` must be in time order. Members point back into it.
#[must_use]
pub fn folder_rows(events: &[StoredFolderEvent]) -> Vec<FolderRow> {
    let mut rows = Vec::new();
    let mut paths: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut landed: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
    for (index, event) in events.iter().enumerate() {
        if event.landed_file.is_some() {
            let last = landed.entry(&event.path).or_insert_with(|| seen(event));
            *last = seen(event).max(*last);
            rows.push(FolderRow {
                verb: verb_of(event),
                offset_ms: event.offset_ms,
                size: event.size,
                members: vec![FolderMember {
                    event: index,
                    size: event.size,
                }],
                group: None,
            });
        } else {
            paths.entry(&event.path).or_default().push(index);
        }
    }

    let mut by_verb: BTreeMap<FolderVerb, Vec<Told<'_>>> = BTreeMap::new();
    for indexes in paths.values_mut() {
        indexes.sort_by_key(|index| (seen(&events[*index]), *index));
        let told = tell(events, indexes);
        // The file came back with its contents, so it isn't gone.
        if told.verb == FolderVerb::Removed
            && landed
                .get(told.path)
                .is_some_and(|back| *back > seen(&events[told.event]))
        {
            continue;
        }
        by_verb.entry(told.verb).or_default().push(told);
    }
    for (verb, mut files) in by_verb {
        files.sort_by(|a, b| (a.offset_ms, a.path).cmp(&(b.offset_ms, b.path)));
        match verb {
            FolderVerb::Moved => rows.extend(moves(events, files)),
            FolderVerb::Renamed if files.len() <= SINGLE_RENAMES => {
                rows.extend(files.iter().map(single));
            }
            _ => rows.extend(places(events, files)),
        }
    }
    rows.sort_by_key(|row| {
        (
            row.offset_ms,
            row.verb,
            row.members.first().map(|m| m.event),
        )
    });
    rows
}

/// When an event happened, as the app saw it. A file can come back carrying an
/// older date than its removal, so its own date alone can't order the two.
fn seen(event: &StoredFolderEvent) -> (i64, i64) {
    (event.observed_at_ms.unwrap_or(event.at_ms), event.at_ms)
}

/// What one path's events, in the order the app saw them, come to: gone if it ended removed, otherwise what
/// happened since it was last removed: a rename, an arrival, or an edit.
fn tell<'a>(events: &'a [StoredFolderEvent], indexes: &[usize]) -> Told<'a> {
    let last = indexes[indexes.len() - 1];
    let since = indexes
        .iter()
        .rposition(|index| events[*index].event == FolderEventKind::Removed)
        .map_or(0, |at| at + 1);
    let latest = |kind: FolderEventKind| {
        indexes[since..]
            .iter()
            .rev()
            .copied()
            .find(|index| events[*index].event == kind)
    };
    let chosen = latest(FolderEventKind::Renamed)
        .or_else(|| latest(FolderEventKind::Added))
        .unwrap_or(last);
    let event = &events[chosen];
    Told {
        verb: match verb_of(event) {
            FolderVerb::Revised => FolderVerb::Edited,
            verb => verb,
        },
        event: chosen,
        path: &event.path,
        previous: event.previous_path.as_deref(),
        offset_ms: indexes
            .iter()
            .map(|index| events[*index].offset_ms)
            .min()
            .unwrap_or(event.offset_ms),
        size: indexes.iter().rev().find_map(|index| events[*index].size),
    }
}

fn single(file: &Told<'_>) -> FolderRow {
    FolderRow {
        verb: file.verb,
        offset_ms: file.offset_ms,
        size: file.size,
        members: vec![member(file)],
        group: None,
    }
}

fn member(file: &Told<'_>) -> FolderMember {
    FolderMember {
        event: file.event,
        size: file.size,
    }
}

/// Group by place: the deepest folder holding nine in ten of the files, then
/// the same again for the rest.
fn places(events: &[StoredFolderEvent], mut files: Vec<Told<'_>>) -> Vec<FolderRow> {
    let mut rows = Vec::new();
    while !files.is_empty() {
        let folder = home(&files);
        let (inside, rest): (Vec<_>, Vec<_>) = files
            .into_iter()
            .partition(|file| under(file.path, &folder).is_some());
        rows.push(group(events, &inside, folder, None));
        files = rest;
    }
    rows
}

/// Group moves by where they went from and to. A moved tree is one move, so
/// the folders both ends share at the tail don't split it.
fn moves(events: &[StoredFolderEvent], files: Vec<Told<'_>>) -> Vec<FolderRow> {
    let mut trees: BTreeMap<(String, String), Vec<Told<'_>>> = BTreeMap::new();
    for file in files {
        let mut from = parts(dir(file.previous.unwrap_or_default()));
        let mut to = parts(dir(file.path));
        while from.last().is_some() && from.last() == to.last() {
            from.pop();
            to.pop();
        }
        trees
            .entry((from.join("/"), to.join("/")))
            .or_default()
            .push(file);
    }
    trees
        .into_values()
        .map(|files| {
            let from = shared(files.iter().map(|file| file.previous.unwrap_or_default()));
            let to = shared(files.iter().map(|file| file.path));
            group(events, &files, to, Some(from))
        })
        .collect()
}

fn group(
    events: &[StoredFolderEvent],
    files: &[Told<'_>],
    folder: String,
    from_folder: Option<String>,
) -> FolderRow {
    if let [file] = files {
        return single(file);
    }
    let (extensions, one_extension) = main_extensions(files);
    let from: Option<BTreeSet<String>> = files
        .iter()
        .map(|file| {
            let url = events[file.event].origin_url.as_deref();
            url.and_then(origin_domain)
        })
        .collect();
    let origins: Vec<String> = from
        .filter(|domains| domains.len() <= NAMED_ORIGINS)
        .map(|domains| domains.into_iter().collect())
        .unwrap_or_default();
    let app = download_app(&events[files[0].event])
        .filter(|app| {
            files
                .iter()
                .all(|file| download_app(&events[file.event]) == Some(app))
        })
        .map(str::to_owned);
    let (subfolders, more_subfolders) = if files.len() > SEARCHABLE_NAMES {
        count_subfolders(files, &folder)
    } else {
        (Vec::new(), 0)
    };
    FolderRow {
        verb: files[0].verb,
        offset_ms: files
            .iter()
            .map(|file| file.offset_ms)
            .min()
            .unwrap_or_default(),
        // A total that leaves some files out isn't the group's size.
        size: files.iter().try_fold(0_u64, |sum, file| {
            file.size.map(|size| sum.saturating_add(size))
        }),
        members: files.iter().map(member).collect(),
        group: Some(FolderGroup {
            folder,
            from_folder,
            extensions,
            one_extension,
            origins,
            app,
            subfolders,
            more_subfolders,
        }),
    }
}

/// The app a file came from, as the text names it.
#[must_use]
pub fn download_app(event: &StoredFolderEvent) -> Option<&str> {
    event
        .downloaded_by
        .as_deref()
        .or(event.source_app.as_deref())
}

/// The host a download came from, without its sign-in, port or path.
#[must_use]
pub fn origin_domain(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let after_scheme = trimmed.split_once("://").map_or(trimmed, |(_, rest)| rest);
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, hp)| hp);
    let host = if host_port.starts_with('[') {
        host_port
            .split(']')
            .next()
            .unwrap_or("")
            .trim_start_matches('[')
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    (!host.is_empty()).then_some(host)
}

/// `path` as seen from inside `folder`, when it is in there.
#[must_use]
pub fn under<'a>(path: &'a str, folder: &str) -> Option<&'a str> {
    if folder.is_empty() {
        return Some(path);
    }
    path.strip_prefix(folder)?.strip_prefix('/')
}

fn dir(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

fn base(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, base)| base)
}

fn parts(path: &str) -> Vec<&str> {
    path.split('/').filter(|part| !part.is_empty()).collect()
}

/// The folder every one of these files is somewhere under.
fn shared<'a>(mut paths: impl Iterator<Item = &'a str>) -> String {
    let mut common = parts(dir(paths.next().unwrap_or_default()));
    for path in paths {
        let same = common
            .iter()
            .zip(parts(dir(path)))
            .take_while(|(a, b)| **a == *b)
            .count();
        common.truncate(same);
    }
    common.join("/")
}

fn home(files: &[Told<'_>]) -> String {
    let mut at = String::new();
    loop {
        let mut steps: BTreeMap<&str, usize> = BTreeMap::new();
        for file in files {
            if let Some((next, _)) = under(file.path, &at).and_then(|rest| rest.split_once('/')) {
                *steps.entry(next).or_default() += 1;
            }
        }
        let Some((next, count)) = steps.into_iter().max_by_key(|(_, count)| *count) else {
            return at;
        };
        if count * 10 < files.len() * 9 {
            return at;
        }
        if !at.is_empty() {
            at.push('/');
        }
        at.push_str(next);
    }
}

fn extension(path: &str) -> Option<String> {
    let (stem, extension) = base(path).rsplit_once('.')?;
    let plain = !stem.is_empty()
        && (1..=12).contains(&extension.len())
        && extension.bytes().all(|b| b.is_ascii_alphanumeric());
    plain.then(|| format!(".{}", extension.to_ascii_lowercase()))
}

fn main_extensions(files: &[Told<'_>]) -> (Vec<String>, bool) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for file in files {
        if let Some(extension) = extension(file.path) {
            *counts.entry(extension).or_default() += 1;
        }
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    match counts.as_slice() {
        [(only, count), ..] if *count == files.len() => (vec![only.clone()], true),
        [(top, count), ..] if count * 2 > files.len() => (vec![top.clone()], false),
        [(top, a), (next, b), ..] if *b > 1 && (a + b) * 2 > files.len() => {
            (vec![top.clone(), next.clone()], false)
        }
        _ => (Vec::new(), false),
    }
}

fn count_subfolders(files: &[Told<'_>], folder: &str) -> (Vec<FolderCount>, usize) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for file in files {
        if let Some((next, _)) = under(file.path, folder).and_then(|rest| rest.split_once('/')) {
            *counts.entry(next).or_default() += 1;
        }
    }
    let mut counts: Vec<_> = counts
        .into_iter()
        .map(|(name, count)| FolderCount {
            name: name.to_owned(),
            count,
        })
        .collect();
    counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
    let more = counts.len().saturating_sub(NAMED_SUBFOLDERS);
    counts.truncate(NAMED_SUBFOLDERS);
    (counts, more)
}

#[cfg(test)]
#[path = "folder_rows_tests.rs"]
mod tests;
