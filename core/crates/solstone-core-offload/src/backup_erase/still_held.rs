// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What still uses an erased thing's pieces after the helper's run, and what of
//! that can go too.
//!
//! The helper knows the places the journal can name: where the thing was, its
//! trash copies, and the archives the offload record names. A copy can also sit
//! where only its content gives it away: in a journal merge's own extraction,
//! or in a media archive that an interrupted offload uploaded and never
//! recorded.
//!
//! **An archive no record here names may still be somebody's only copy.** The
//! record is restored along with an older backup, another computer's copy of
//! this journal keeps its own, and pruning drops the backups that held a record
//! long before the archive it names. So a file goes from one only when this
//! computer made the archive, no offload record names it, here or in any
//! backup, nor does a line cut from one, it is old enough that nothing is about
//! to record it, and nothing kept could be the same file. Anything less leaves
//! it alone, and the owner is told some backups still hold the thing.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use solstone_core_backup_runtime::engine::BackupServices;
use solstone_core_backup_runtime::erase_paths::{Destination, has_tag, this_computer};
use solstone_core_retention::content::JournalMedia;
use solstone_core_retention::restore_intent::in_a_restores_folder;
use solstone_core_retention::{ContentName, MediaClassifier as _};
use solstone_core_trash::backup_erase::{Entry, path_in_trash};

use super::Recording;
use crate::ledger::set_aside;

const MERGE_WORK: &str = "imports/archive-merge-work";
const RECORD_DIR: &str = "health/offload";
/// An offload records what it uploaded at the end of its batch, on whichever
/// computer it runs.
const RECORDED_WITHIN: SignedDuration = SignedDuration::from_hours(24);

/// One entry the first run left with pieces in use.
pub(super) struct Leftover {
    pub pieces: BTreeSet<String>,
    /// A journal at another place holds it: those backups are only read.
    pub elsewhere: bool,
    /// The recordings it erased whole.
    pub recordings: Vec<Recording>,
}

/// What the second look found.
#[derive(Debug, Default)]
pub(super) struct Found {
    /// More for the helper to remove.
    pub targets: Vec<Value>,
    pub archives: BTreeMap<String, Vec<Value>>,
    /// Entries something kept shares a piece with.
    pub kept: BTreeSet<String>,
    /// Entries something was left alone for, though it may hold them.
    pub left: BTreeSet<String>,
    /// Entries an archive too new to judge may hold.
    pub too_new: BTreeSet<String>,
}

/// The data pieces the helper's saved list gives each entry.
pub(super) fn saved_pieces(state: &Path) -> Option<BTreeMap<String, BTreeSet<String>>> {
    let state: Value = serde_json::from_slice(&std::fs::read(state).ok()?).ok()?;
    let entries = state.get("entries")?.as_object()?;
    entries
        .iter()
        .map(|(entry, pieces)| {
            let data = pieces
                .as_array()?
                .iter()
                .filter_map(|piece| piece.as_str()?.strip_prefix("data:"))
                .map(str::to_owned)
                .collect();
            Some((entry.clone(), data))
        })
        .collect()
}

pub(super) fn look(
    journal: &Path,
    services: &BackupServices<'_>,
    destination: &Destination,
    roots: &[String],
    leftovers: &BTreeMap<String, Leftover>,
) -> Result<Found, &'static str> {
    let listing = destination.snapshots(services).map_err(|_| "offline")?;
    let listed: BTreeSet<&str> = listing
        .iter()
        .filter_map(|row| row.get("id")?.as_str())
        .collect();
    let archives: BTreeMap<&str, &Value> = listing
        .iter()
        .filter(|row| has_tag(row, super::OFFLOAD_TAG))
        .filter_map(|row| Some((row.get("id")?.as_str()?, row)))
        .collect();
    let pieces = leftovers
        .values()
        .flat_map(|leftover| leftover.pieces.iter().cloned())
        .collect();
    let uses = destination.uses(services, &pieces).map_err(|_| "offline")?;

    let here = Record::here(journal).map_err(|()| "ledger")?;
    let cut = Record::cut(journal).map_err(|()| "ledger")?;
    let computer = this_computer();
    let mut backed_up = None;
    let mut found = Found::default();
    for (entry, leftover) in leftovers {
        // By file: the pieces of this entry that something kept uses, and the
        // copies in a merge's own folders and in archives nothing here names.
        let mut kept: BTreeSet<&str> = BTreeSet::new();
        let mut scratch: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        let mut unnamed: BTreeSet<(&str, &str)> = BTreeSet::new();
        for used in uses
            .iter()
            .filter(|used| leftover.pieces.contains(&used.piece))
        {
            let snapshot = used.snapshot.as_str();
            if merge_scratch(roots, &used.path).is_some() {
                scratch.entry(&used.path).or_default().insert(snapshot);
            } else if !listed.contains(snapshot) {
                // Made since the listing, so nothing is known of it.
                found.too_new.insert(entry.clone());
            } else if let Some(archive) = archives.get(snapshot) {
                if !here.names(archive) {
                    unnamed.insert((snapshot, &used.path));
                } else if here.names_for(archive, &leftover.recordings) {
                    // The recording's own archive, though not where the record
                    // says its files are.
                    found.left.insert(entry.clone());
                } else {
                    kept.insert(&used.piece);
                }
            } else {
                if in_journal(roots, &used.path).is_some_and(in_a_restores_folder) {
                    // A copy a restore was making or set aside. It isn't shown to
                    // be the erased thing's own, nor that anyone kept it.
                    found.left.insert(entry.clone());
                }
                kept.insert(&used.piece);
            }
        }
        if !kept.is_empty() {
            found.kept.insert(entry.clone());
        }
        let same_as_kept =
            |file: &BTreeSet<String>| file.iter().all(|piece| kept.contains(piece.as_str()));

        // A merge's own copies: a restore leaves them out. An erased recording's
        // sound or screen names the folder its other files are in, which may
        // have changed since; anything else names only itself.
        let mut folders: BTreeSet<String> = BTreeSet::new();
        for (path, snapshots) in scratch {
            let place = merge_scratch(roots, path).ok_or("error")?;
            if folders
                .iter()
                .any(|folder| Path::new(&place.file).starts_with(folder))
            {
                continue;
            }
            // One backup after another holds the same copy, so the first that is
            // all this entry's settles it.
            let mut whole = false;
            for snapshot in snapshots {
                let file = pieces_of(services, destination, snapshot, path)?;
                if file.is_subset(&leftover.pieces) {
                    whole = true;
                    if !same_as_kept(&file) {
                        let folder = place
                            .recording
                            .filter(|_| !leftover.recordings.is_empty() && is_media(path));
                        folders.insert(folder.unwrap_or(place.file));
                    }
                    break;
                }
            }
            if !whole {
                found.left.insert(entry.clone());
            }
        }
        found.targets.extend(
            folders
                .into_iter()
                .map(|path| json!({"entry": entry, "path": path})),
        );

        let mut whole = Vec::new();
        let mut left = leftover.elsewhere && !unnamed.is_empty();
        for (snapshot, path) in unnamed {
            let archive = archives[snapshot];
            if backed_up.is_none() {
                backed_up = Some(Record::in_backups(services, destination)?);
            }
            if !made_by(archive, computer.as_deref())
                || cut.names(archive)
                || backed_up
                    .as_ref()
                    .is_none_or(|record| record.names(archive))
            {
                left = true;
            } else if !settled(archive) {
                found.too_new.insert(entry.clone());
            } else {
                let file = pieces_of(services, destination, snapshot, path)?;
                // A kept recording may be the same, and this its only copy.
                if file.is_subset(&leftover.pieces) && !same_as_kept(&file) {
                    whole.push((snapshot, path));
                } else {
                    left = true;
                }
            }
        }
        if left {
            found.left.insert(entry.clone());
            continue;
        }
        for (snapshot, path) in whole {
            found
                .archives
                .entry(snapshot.to_owned())
                .or_default()
                .push(json!({"entry": entry, "path": path}));
        }
    }
    Ok(found)
}

/// The entries whose erased thing may still be in an archive the record names:
/// `may_hold` has each one's archives, by the id they were recorded by, and the
/// paths in them. An archive made since the thing went to the trash holds what
/// took its place.
pub(super) fn in_a_named_archive(
    services: &BackupServices<'_>,
    destination: &Destination,
    entries: &[&Entry],
    may_hold: &BTreeMap<String, BTreeMap<String, Vec<String>>>,
) -> Result<BTreeSet<String>, &'static str> {
    if may_hold.is_empty() {
        return Ok(BTreeSet::new());
    }
    let listing = destination.snapshots(services).map_err(|_| "offline")?;
    let at = |time: &str| {
        solstone_core_time::parse_rfc3339(time)
            .ok()
            .map(|at| at.timestamp())
    };
    // An archive that can't be read now may be read later, so nothing is said yet.
    let holds = |entry: &Entry, recorded: &str, paths: &[String]| {
        for archive in &listing {
            let word = |key: &str| archive.get(key).and_then(Value::as_str);
            let rewritten = word("original") == Some(recorded);
            if !rewritten && word("id") != Some(recorded) {
                continue;
            }
            if let (Some(made), Some(gone)) = (word("time").and_then(at), at(&entry.trashed_at))
                && made > gone
            {
                continue;
            }
            // Only one that was rewritten can be without a file it was made of.
            if !rewritten {
                return Ok(true);
            }
            let id = word("id").unwrap_or(recorded);
            for path in paths {
                let Some((folder, name)) = path.rsplit_once('/') else {
                    return Ok(true);
                };
                let files = destination
                    .folder(services, id, folder)
                    .map_err(|_| "offline")?;
                let named = |file: &Value| file.get("name").and_then(Value::as_str) == Some(name);
                if files.iter().any(named) {
                    return Ok(true);
                }
            }
        }
        Ok::<_, &'static str>(false)
    };
    let mut held = BTreeSet::new();
    for entry in entries {
        for (recorded, paths) in may_hold.get(&entry.id).into_iter().flatten() {
            if holds(entry, recorded, paths)? {
                held.insert(entry.id.clone());
                break;
            }
        }
    }
    Ok(held)
}

/// Of `entries`, recordings no backup of the journal holds, those a media
/// archive nothing here names could: with no copy to compare, only its time
/// says it might. Offload takes a recording as soon as it is processed, so one
/// can reach an archive before any backup.
pub(super) fn in_an_archive_only(
    journal: &Path,
    services: &BackupServices<'_>,
    destination: &Destination,
    entries: &[&Entry],
) -> Result<BTreeSet<String>, &'static str> {
    let made = |archive: &Value| {
        let at = archive.get("time").and_then(Value::as_str)?;
        Some(solstone_core_time::parse_rfc3339(at).ok()?.timestamp())
    };
    // The recording's own day, whatever its time zone, to its erase.
    let could_hold = |entry: &Entry, archive: &Value| {
        let Some(at) = made(archive) else { return true };
        let erased = solstone_core_time::parse_rfc3339(&entry.erased_at);
        !erased.is_ok_and(|erased| at > erased.timestamp())
            && entry.paths.iter().any(|path| {
                path.strip_prefix("chronicle/")
                    .and_then(|path| day_start(path.get(..8)?))
                    .is_some_and(|day| at >= day - SignedDuration::from_hours(24))
            })
    };
    let entries: Vec<&&Entry> = entries
        .iter()
        .filter(|entry| {
            entry
                .paths
                .iter()
                .any(|path| path.starts_with("chronicle/"))
        })
        .collect();
    if entries.is_empty() {
        return Ok(BTreeSet::new());
    }
    let here = Record::here(journal).map_err(|()| "ledger")?;
    let listing = destination.snapshots(services).map_err(|_| "offline")?;
    let unnamed: Vec<&Value> = listing
        .iter()
        .filter(|row| has_tag(row, super::OFFLOAD_TAG) && !here.names(row))
        .collect();
    Ok(entries
        .into_iter()
        .filter(|entry| unnamed.iter().any(|archive| could_hold(entry, archive)))
        .map(|entry| entry.id.clone())
        .collect())
}

/// The first moment of a `YYYYMMDD` day, in UTC.
fn day_start(day: &str) -> Option<Timestamp> {
    let day = jiff::civil::Date::strptime("%Y%m%d", day).ok()?;
    jiff::tz::Offset::UTC.to_timestamp(day.at(0, 0, 0, 0)).ok()
}

/// One file of a merge's own copies, from the journal's root.
struct Scratch {
    file: String,
    /// The recording's whole folder, when it is part of one.
    recording: Option<String>,
}

/// A path in a backup, from the journal's root.
fn in_journal<'a>(roots: &[String], path: &'a str) -> Option<&'a str> {
    roots
        .iter()
        .find_map(|root| path.strip_prefix(root)?.strip_prefix('/'))
}

/// A file's place, when it is one of a merge's own copies under this journal.
fn merge_scratch(roots: &[String], path: &str) -> Option<Scratch> {
    let file = in_journal(roots, path)?;
    let parts: Vec<&str> = file
        .strip_prefix(MERGE_WORK)?
        .strip_prefix('/')?
        .split('/')
        .collect();
    let copied = match parts[..] {
        [name, _, ..] if name.starts_with("extract-") => 1,
        ["runs", _, "staged-publish", _, ..] => 3,
        _ => return None,
    };
    // Every recording's folder is named by its key first.
    let is_recording = |name: &str| {
        solstone_core_format::segment::segment_key(name).is_some_and(|key| name.starts_with(&key))
    };
    let recording = (copied..parts.len() - 1)
        .find(|at| is_recording(parts[*at]))
        .map(|at| format!("{MERGE_WORK}/{}", parts[..=at].join("/")));
    Some(Scratch {
        file: file.to_owned(),
        recording,
    })
}

/// Whether a file is a recording's own sound, screen or the like.
fn is_media(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .and_then(ContentName::new)
        .is_some_and(|name| JournalMedia.is_owner_media(&name))
}

/// Whether this computer made an archive. One whose name isn't known, here or
/// there, counts as another's.
fn made_by(archive: &Value, computer: Option<&str>) -> bool {
    computer
        .is_some_and(|computer| archive.get("hostname").and_then(Value::as_str) == Some(computer))
}

/// Whether an archive is past the time its own batch takes to record it.
fn settled(archive: &Value) -> bool {
    archive
        .get("time")
        .and_then(Value::as_str)
        .and_then(|at| solstone_core_time::parse_rfc3339(at).ok())
        .is_some_and(|at| at.timestamp() + RECORDED_WITHIN < Timestamp::now())
}

/// The pieces a file in a backup is made of.
fn pieces_of(
    services: &BackupServices<'_>,
    destination: &Destination,
    snapshot: &str,
    path: &str,
) -> Result<BTreeSet<String>, &'static str> {
    let (folder, name) = path.rsplit_once('/').ok_or("error")?;
    let folder = if folder.is_empty() { "/" } else { folder };
    destination
        .folder(services, snapshot, folder)
        .map_err(|_| "offline")?
        .iter()
        .find(|node| node.get("name").and_then(Value::as_str) == Some(name))
        .and_then(|node| node.get("content")?.as_array())
        .and_then(|pieces| {
            pieces
                .iter()
                .map(|piece| piece.as_str().map(str::to_owned))
                .collect()
        })
        .filter(|pieces: &BTreeSet<String>| !pieces.is_empty())
        .ok_or("offline")
}

/// The rows of one or more offload records that name an archive. An archive
/// counts as named when its id, or the id it was rewritten from, appears in one
/// by its first eight characters: older rows carry short ids, and a match too
/// many only leaves an archive alone.
#[derive(Default)]
struct Record(Vec<String>);

impl Record {
    /// The list of rewritten archives sits beside the record and names every one
    /// in the storage, so only rows of the record count.
    fn read(&mut self, text: &str) {
        self.0.extend(
            text.lines()
                .filter(|line| line.contains("snapshot_id"))
                .map(str::to_owned),
        );
    }

    fn names(&self, archive: &Value) -> bool {
        self.rows_naming(archive).next().is_some()
    }

    /// Whether it names an archive as one of these recordings' own.
    fn names_for(&self, archive: &Value, recordings: &[Recording]) -> bool {
        self.rows_naming(archive)
            .filter_map(|row| serde_json::from_str::<Value>(row).ok())
            .any(|row| {
                let word = |key: &str| row.get(key).and_then(Value::as_str);
                recordings.iter().any(|recording| {
                    word("day") == Some(&recording.day)
                        && word("stream") == Some(&recording.stream)
                        && match word("segment_dir") {
                            Some(dir) => dir == recording.dir,
                            None => word("segment") == recording.key().as_deref(),
                        }
                })
            })
    }

    fn rows_naming<'a>(&'a self, archive: &'a Value) -> impl Iterator<Item = &'a str> {
        let ids: Vec<&str> = ["id", "original"]
            .iter()
            .filter_map(|key| archive.get(key)?.as_str()?.get(..8))
            .collect();
        self.0
            .iter()
            .map(String::as_str)
            .filter(move |row| ids.iter().any(|id| row.contains(id)))
    }

    /// This journal's own.
    fn here(journal: &Path) -> Result<Self, ()> {
        Self::of(journal, |name| {
            Path::new(name)
                .extension()
                .is_some_and(|ext| ext == "jsonl")
        })
    }

    /// The lines cut from it. One may have named the only copy of something, so
    /// nothing goes from an archive it names. It isn't the record's word that
    /// the archive held something else, so `here` leaves them out.
    fn cut(journal: &Path) -> Result<Self, ()> {
        Self::of(journal, set_aside::is_copy)
    }

    fn of(journal: &Path, counts: impl Fn(&OsStr) -> bool) -> Result<Self, ()> {
        let mut record = Self::default();
        let entries = match std::fs::read_dir(journal.join(RECORD_DIR)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(record),
            Err(_) => return Err(()),
        };
        for entry in entries {
            let entry = entry.map_err(|_| ())?;
            if counts(&entry.file_name()) {
                let bytes = std::fs::read(entry.path()).map_err(|_| ())?;
                record.read(&String::from_utf8_lossy(&bytes));
            }
        }
        Ok(record)
    }

    /// Those inside every backup, of this journal at any place and of any other
    /// journal in the same storage. A folder is read only from a backup with a
    /// version of a file not read yet.
    fn in_backups(
        services: &BackupServices<'_>,
        destination: &Destination,
    ) -> Result<Self, &'static str> {
        // Wherever each journal sat: another computer writes its own paths.
        let patterns =
            ["*.jsonl", &set_aside::pattern()].map(|files| format!("/**/{RECORD_DIR}/{files}"));
        let rows = destination
            .files_matching(services, &patterns)
            .map_err(|_| "offline")?;
        let mut versions = BTreeSet::new();
        let mut read = BTreeSet::new();
        let mut record = Self::default();
        for (snapshot, file) in matches(&rows)? {
            let path = file.get("path").and_then(Value::as_str).ok_or("offline")?;
            let version = ["size", "mtime"].map(|key| file.get(key).map(Value::to_string));
            let (folder, _) = path.rsplit_once('/').ok_or("offline")?;
            // One read of a folder brings every file in it.
            if versions.insert((path, version)) && read.insert((snapshot, folder)) {
                record.read(
                    &destination
                        .folder_text(services, snapshot, folder)
                        .map_err(|_| "offline")?,
                );
            }
        }
        Ok(record)
    }
}

/// The entries whose paths a backup also has inside one of these items, which are
/// still in the trash and don't say what they are.
pub(super) fn in_an_unread_item(
    services: &BackupServices<'_>,
    destination: &Destination,
    roots: &[String],
    entries: &[&Entry],
    unread: &[String],
) -> Result<BTreeSet<String>, &'static str> {
    let mut places: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for (entry, path) in entries.iter().flat_map(|entry| {
        entry
            .paths
            .iter()
            .map(move |path| (entry.id.as_str(), path))
    }) {
        for item in unread {
            let place = path_in_trash(item, path);
            for root in roots {
                places
                    .entry(format!("{root}/{place}"))
                    .or_default()
                    .insert(entry);
            }
        }
    }
    // Each path by itself: an item can hold far more than was erased. What a
    // pattern gives a meaning matches any one character, and the answer is
    // compared with the path itself.
    let patterns: Vec<String> = places
        .keys()
        .map(|place| place.replace(['*', '?', '[', ']', '\\'], "?"))
        .collect();
    let mut held = BTreeSet::new();
    for patterns in by_length(&patterns) {
        let rows = destination
            .files_matching(services, patterns)
            .map_err(|_| "offline")?;
        for (_, file) in matches(&rows)? {
            let path = file.get("path").and_then(Value::as_str).ok_or("offline")?;
            held.extend(
                places
                    .get(path)
                    .into_iter()
                    .flatten()
                    .map(|id| (*id).to_owned()),
            );
        }
    }
    Ok(held)
}

/// Runs of patterns short enough for one command line everywhere.
fn by_length(patterns: &[String]) -> impl Iterator<Item = &[String]> {
    const LONGEST: usize = 16_000;
    let mut length = 0;
    patterns.chunk_by(move |_, next| {
        length += next.len();
        let fits = length < LONGEST;
        if !fits {
            length = 0;
        }
        fits
    })
}

/// Each file a search found, with the backup that holds it.
fn matches(rows: &[Value]) -> Result<Vec<(&str, &Value)>, &'static str> {
    let mut found = Vec::new();
    for row in rows {
        let snapshot = row
            .get("snapshot")
            .and_then(Value::as_str)
            .ok_or("offline")?;
        let files = row
            .get("matches")
            .and_then(Value::as_array)
            .ok_or("offline")?;
        found.extend(files.iter().map(|file| (snapshot, file)));
    }
    Ok(found)
}

/// The entries a ZIP uploaded for a journal merge may still hold, here or in a
/// backup. A ZIP can't be rewritten.
pub(super) fn in_uploaded_zips(
    journal: &Path,
    services: &BackupServices<'_>,
    destination: &Destination,
    entries: &[&Entry],
) -> Result<BTreeSet<String>, &'static str> {
    let mut held = BTreeSet::new();
    // Each merge's import, to the entries its ZIP may hold and isn't here for.
    let mut gone: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for merge in merges(journal).map_err(|_| "error")? {
        let may_hold: BTreeSet<String> = entries
            .iter()
            .filter(|entry| merge.may_hold(entry))
            .map(|entry| entry.id.clone())
            .collect();
        if may_hold.is_empty() {
            continue;
        }
        if merge.zip_is_here || !merge.can_be_searched {
            held.extend(may_hold);
        } else {
            gone.insert(merge.import, may_hold);
        }
    }
    if gone.is_empty() {
        return Ok(held);
    }
    // Wherever the journal sat, and without its own path in the pattern, where a
    // bracket or a star would be read as one. The page's own copies are there
    // too, one folder further in.
    let patterns: Vec<String> = gone
        .keys()
        .flat_map(|import| {
            ["*.zip", "preview-*/*"].map(|file| format!("/**/imports/{import}/{file}"))
        })
        .collect();
    let rows = destination
        .files_matching(services, &patterns)
        .map_err(|_| "offline")?;
    for (_, file) in matches(&rows)? {
        let path = file.get("path").and_then(Value::as_str).ok_or("offline")?;
        for (import, entries) in &gone {
            if path.contains(&format!("/imports/{import}/")) {
                held.extend(entries.iter().cloned());
            }
        }
    }
    Ok(held)
}

/// One import that merged a journal ZIP uploaded through the import page, or
/// one whose record can't be read, which may have.
struct Merge {
    import: String,
    zip_is_here: bool,
    /// The import and its upload are named so that a backup can be asked for it.
    can_be_searched: bool,
    /// When it was uploaded, if that was recorded.
    uploaded: Option<Timestamp>,
    /// What the run recorded, when it can be read.
    log: Option<String>,
    /// It left out things it found already here, and doesn't name them.
    skipped: bool,
}

impl Merge {
    fn may_hold(&self, entry: &Entry) -> bool {
        entry.paths.iter().any(|path| {
            let named = |text: &str| {
                serde_json::to_string(text)
                    .is_ok_and(|text| self.log.as_ref().is_some_and(|log| log.contains(&text)))
            };
            let mut parts = path.split('/');
            let (kind, name) = (parts.next(), parts.next().unwrap_or_default());
            // Recordings and imports are named by where their folder landed,
            // whatever was erased of it, people and facets by their own id.
            let dated = matches!(kind, Some("chronicle" | "imports"));
            let shortest = if kind == Some("chronicle") { 3 } else { 2 };
            let places = path
                .match_indices('/')
                .map(|(end, _)| &path[..end])
                .chain([path.as_str()])
                .skip(shortest - 1);
            if places.into_iter().any(named) || (!dated && named(name)) {
                return true;
            }
            // Made after the upload, whatever its time zone.
            let later = dated
                && name
                    .get(..8)
                    .and_then(day_start)
                    .zip(self.uploaded)
                    .is_some_and(|(day, uploaded)| day - SignedDuration::from_hours(24) > uploaded);
            (self.log.is_none() || self.skipped) && !later
        })
    }
}

fn is_zip(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
}

/// Whether an import's folder still holds a ZIP, or the upload its record
/// names, or a copy the page made to preview one.
fn has_upload(folder: &Path, upload: Option<&str>) -> std::io::Result<bool> {
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if Some(&*name) == upload || is_zip(&name) {
            return Ok(true);
        }
        if name.starts_with("preview-")
            && entry.file_type()?.is_dir()
            && std::fs::read_dir(entry.path())?.next().is_some()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn merges(journal: &Path) -> std::io::Result<Vec<Merge>> {
    let entries = match std::fs::read_dir(journal.join("imports")) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    // A ZIP waiting in the trash still holds what it held, and can come back.
    let in_trash = solstone_core_trash::held_paths(journal).map_err(std::io::Error::other)?;
    let mut merges = Vec::new();
    for entry in entries {
        let folder = entry?.path();
        let record = match std::fs::read(folder.join("import.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).ok().filter(Value::is_object),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                continue;
            }
            Err(_) => None,
        };
        // One cut short may be a merge's.
        let torn = record.is_none();
        let record = record.unwrap_or_default();
        let word = |key: &str| record.get(key).and_then(Value::as_str);
        let is_merge = record.get("merge_log_path").is_some()
            || ["source_type", "source_hint"]
                .iter()
                .any(|key| word(key) == Some("journal_archive"));
        if !(torn || is_merge) {
            continue;
        }
        let Some(import) = folder.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        // A stored path is from wherever the journal was then, so only its end
        // is used. A file the owner pointed at elsewhere was never in here, but
        // the page's own copy of it was.
        let upload = word("file_path")
            .filter(|path| {
                path.replace('\\', "/")
                    .contains(&format!("/imports/{import}/"))
            })
            .and_then(|path| path.rsplit(['/', '\\']).next());
        let run = word("merge_log_path").and_then(|path| {
            path.rsplit(['/', '\\'])
                .nth(1)
                .map(|run| journal.join(MERGE_WORK).join("runs").join(run))
        });
        let count = |key: &str| {
            record
                .get("merge_summary")
                .and_then(|summary| summary.get(key))
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        merges.push(Merge {
            import: import.to_owned(),
            zip_is_here: has_upload(&folder, upload)?
                || in_trash
                    .iter()
                    .any(|path| path.starts_with(&format!("imports/{import}/"))),
            can_be_searched: upload.is_none_or(is_zip)
                && import
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)),
            uploaded: record
                .get("upload_timestamp")
                .and_then(Value::as_f64)
                .and_then(|at| Timestamp::from_millisecond(at as i64).ok()),
            log: run.and_then(|run| std::fs::read_to_string(run.join("decision-log.jsonl")).ok()),
            skipped: count("segments_skipped") + count("imports_skipped") > 0,
        });
    }
    Ok(merges)
}
