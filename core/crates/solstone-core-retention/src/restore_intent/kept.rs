// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a restore set aside, once its owner erases the recording it came from.
//!
//! Erased means erased, so the copy goes too. It is told by the recording its
//! removal record names, or, for a copy made for an upload, by the name and
//! contents of the file. A copy that can't be told stays.

use std::fs;
use std::io::{self, BufRead as _};
use std::path::{Component, Path};
use std::time::UNIX_EPOCH;

use solstone_core_journal_io::activity_obligations::is_stage_namespace_name;
use solstone_core_journal_io::durability::SET_ASIDE_MARKER;
use solstone_core_journal_io::is_incidental_file_name;
use solstone_core_journal_io::media::{
    InterruptedRemovalRecord, REMOVAL_ORIGINAL_LEAF, REMOVAL_RECORD_LEAF,
};
use solstone_core_segment::{OwnerDeletionState, owner_deletion_state};
use solstone_core_trash::{Item, held_file, holding, set_aside};

/// Where a restore keeps what it set aside.
pub(super) const OFFLOAD: &str = "health/offload";

/// Whether a line of a day's offload record was cut off and set aside. It may
/// have named the only copy of a file.
pub(crate) fn lost_a_line(journal: &Path, day: &str) -> bool {
    let cut = format!("{day}{SET_ASIDE_MARKER}");
    fs::read_dir(journal.join(OFFLOAD)).map_or(true, |mut files| {
        files.any(|file| {
            file.map_or(true, |file| {
                file.file_name().to_string_lossy().starts_with(&cut)
            })
        })
    })
}

/// Move every copy a restore set aside of what `item` holds into the item, so it
/// goes when the item does. For a kind's
/// [`prepare_erase`](solstone_core_trash::Kind::prepare_erase): an error is a
/// copy that couldn't be moved, and the erase is tried again. Moved whole, since
/// a folder stopped half-way out couldn't be told any more.
pub fn erase_set_aside(journal: &Path, item: &Item) -> Result<(), String> {
    let offload = journal.join(OFFLOAD);
    // Listed whole first, since the ones that match leave as this goes on.
    let folders = fs::read_dir(&offload).and_then(Iterator::collect::<io::Result<Vec<_>>>);
    let mut folders = match folders {
        Ok(folders) => folders,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            log::warn!("trash item {}: {OFFLOAD}: {error}", item.id);
            return Ok(());
        }
    };
    folders.sort_by_key(fs::DirEntry::file_name);
    for folder in folders {
        let name = folder.file_name();
        let Some((name, place)) = name.to_str().and_then(|name| Some((name, place_of(name)?)))
        else {
            continue;
        };
        if folder.file_type().is_ok_and(|kind| !kind.is_dir()) {
            continue;
        }
        let ours = match &place {
            Some(place) => is_original_of(journal, item, &folder.path(), place),
            None => is_copy_of(journal, item, &folder.path()),
        };
        match ours {
            Ok(false) => {}
            Ok(true) => set_aside(journal, item, &format!("{OFFLOAD}/{name}"))
                .map_err(|error| format!("{name}: {error}"))?,
            Err(error) => log::warn!("trash item {}: {name} is kept: {error}", item.id),
        }
    }
    Ok(())
}

/// The files a restore set aside that are still here, as paths in the journal.
/// Each may be a recording nobody else has, or a copy of one its owner erased
/// since and [`erase_set_aside`] couldn't tell. A folder that can't be looked
/// into is named itself, since something is in it.
pub fn set_aside_here(journal: &Path) -> io::Result<Vec<String>> {
    let folders = match fs::read_dir(journal.join(OFFLOAD)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        folders => folders?,
    };
    let mut here = Vec::new();
    for folder in folders {
        let folder = folder?;
        let name = folder.file_name();
        let Some(name) = name.to_str().filter(|name| place_of(name).is_some()) else {
            continue;
        };
        if folder.file_type().is_ok_and(|kind| !kind.is_dir()) {
            continue;
        }
        let place = format!("{OFFLOAD}/{name}");
        match files_in(&folder.path()) {
            Ok(files) => here.extend(
                files
                    .into_iter()
                    .filter(|file| file != REMOVAL_RECORD_LEAF)
                    .map(|file| format!("{place}/{file}")),
            ),
            // Gone since the folder was listed: an erase takes one whole.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => here.push(place),
        }
    }
    here.sort();
    Ok(here)
}

/// Where in the journal a set-aside folder was, from the name
/// `carried::kept_as` gave it: its day's folder and maybe a stream's, or
/// `None` for the journal's root. Nothing for any other name.
fn place_of(name: &str) -> Option<Option<String>> {
    let (name, stamp) = name.rsplit_once(SET_ASIDE_MARKER)?;
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !stamp.splitn(2, '-').all(digits) {
        return None;
    }
    let (place, own) = name.rsplit_once("tmp-offload-")?;
    if own.len() != 32 || !own.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    if place.is_empty() {
        return Some(None);
    }
    // Streams have dots in their names, days don't.
    let place = place.strip_suffix('.')?;
    Some(Some(match place.split_once('.') {
        Some((day, stream)) => format!("chronicle/{day}/{stream}"),
        None => format!("chronicle/{place}"),
    }))
}

/// Where backups may hold a folder a restore set aside, from its name alone:
/// where it is now, and where it was before when the name says so. `None` for
/// any name a restore wouldn't give.
pub fn set_aside_places(name: &str) -> Option<Vec<String>> {
    let place = place_of(name).filter(|_| plain(name))?;
    let mut places = vec![format!("{OFFLOAD}/{name}")];
    if let Some(place) = place {
        let mut parts = place.split('/').skip(1);
        let day = parts.next()?;
        if day.len() != 8 || !day.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        if parts.any(|stream| stream.is_empty() || stream.starts_with('.')) {
            return None;
        }
        let (_, own) = name
            .rsplit_once(SET_ASIDE_MARKER)?
            .0
            .rsplit_once("tmp-offload-")?;
        places.push(format!("{place}/.tmp-offload-{own}"));
    }
    Some(places)
}

/// Whether a path in the journal is in a folder a restore works in or set
/// aside. What is there may be a copy of anything.
pub fn in_a_restores_folder(path: &str) -> bool {
    path.strip_prefix(OFFLOAD)
        .and_then(|rest| rest.strip_prefix('/')?.split('/').next())
        .is_some_and(|name| place_of(name).is_some())
        || path
            .split('/')
            .any(|name| is_stage_namespace_name(name.as_ref()))
}

/// An original an approval had moved aside, before the owner let go of it.
fn is_original_of(journal: &Path, item: &Item, folder: &Path, place: &str) -> io::Result<bool> {
    let mut files = files_in(folder)?;
    files.sort();
    if files != [REMOVAL_ORIGINAL_LEAF, REMOVAL_RECORD_LEAF] {
        return Ok(false);
    }
    let written = folder.join(REMOVAL_RECORD_LEAF);
    let record: InterruptedRemovalRecord = serde_json::from_slice(&fs::read(&written)?)?;
    if record.version != 1 || !plain(&record.source) || !plain(&record.name) {
        return Err(io::Error::other("its record can't be understood"));
    }
    let source = format!("{place}/{}", record.source);
    let original = format!("{source}/{}", record.name);
    if !item.paths.iter().any(|held| within(&original, held)) {
        return Ok(false);
    }
    let since = modified_ms(&written).ok_or_else(|| io::Error::other("its record has no time"))?;
    // One moved aside since belongs to a recording that came later.
    if trashed_ms(item)? < since {
        return Ok(false);
    }
    let kept = folder.join(REMOVAL_ORIGINAL_LEAF);
    let has_it = |id: &str| {
        let held = held_file(journal, id, &original).map_err(io::Error::other)?;
        same_contents(&kept, &held)
    };
    // Let go of by itself. A file that took its name since isn't it.
    let by_itself = item.paths.contains(&original) && has_it(&item.id)?;
    // Something else in the trash may still bring it back, unless that was
    // there before the original was moved, or is known not to have it.
    for other in holding(journal).map_err(io::Error::other)? {
        if other.id != item.id
            && other.paths.iter().any(|held| within(&original, held))
            && trashed_ms(&other)? >= since
            && (!by_itself || has_it(&other.id)?)
        {
            return Ok(false);
        }
    }
    match recording(&journal.join(&source)) {
        Recording::Gone => Ok(true),
        Recording::Live => Ok(by_itself),
        Recording::Unclear => Err(io::Error::other("its recording can't be read")),
    }
}

/// A copy made for an upload, which nothing names.
fn is_copy_of(journal: &Path, item: &Item, folder: &Path) -> io::Result<bool> {
    let files = files_in(folder)?;
    let [name] = files.as_slice() else {
        return Ok(false);
    };
    for held in &item.paths {
        let file = if held.rsplit('/').next() == Some(name) {
            held.clone()
        } else {
            format!("{held}/{name}")
        };
        let file = held_file(journal, &item.id, &file).map_err(io::Error::other)?;
        if same_contents(&folder.join(name), &file)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn trashed_ms(item: &Item) -> io::Result<i64> {
    let at: jiff::Timestamp = item.trashed_at.parse().map_err(io::Error::other)?;
    Ok(at.as_millisecond())
}

/// The names in a folder that holds nothing but files, without what a system
/// leaves in a folder somebody looked at.
fn files_in(folder: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for file in fs::read_dir(folder)? {
        let file = file?;
        if !file.file_type()?.is_file() {
            return Err(io::Error::other("it holds more than files"));
        }
        if is_incidental_file_name(&file.file_name()) {
            continue;
        }
        let name = file.file_name().into_string();
        names.push(name.map_err(|_| io::Error::other("a name in it can't be read"))?);
    }
    Ok(names)
}

/// Whether `name` is one name, and no path.
fn plain(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(parts.next(), Some(Component::Normal(part)) if part == name) && parts.next().is_none()
}

/// Whether a recording is still in the journal.
pub(crate) enum Recording {
    Live,
    Gone,
    /// It can't be told, so nothing may depend on it.
    Unclear,
}

pub(crate) fn recording(folder: &Path) -> Recording {
    match (fs::symlink_metadata(folder), owner_deletion_state(folder)) {
        (_, Ok(OwnerDeletionState::Deleted | OwnerDeletionState::Staged)) => Recording::Gone,
        (Ok(found), Ok(OwnerDeletionState::Live)) if found.is_dir() => Recording::Live,
        (Err(error), Ok(OwnerDeletionState::Live)) if error.kind() == io::ErrorKind::NotFound => {
            Recording::Gone
        }
        _ => Recording::Unclear,
    }
}

/// Whether `path` is `held` or something in it.
pub(crate) fn within(path: &str, held: &str) -> bool {
    path.strip_prefix(held)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether two files hold the same. One that isn't there holds nothing.
fn same_contents(one: &Path, other: &Path) -> io::Result<bool> {
    let size = |path: &Path| match fs::symlink_metadata(path) {
        Ok(found) => Ok(Some(found.len())),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    };
    let (one_size, other_size) = (size(one)?, size(other)?);
    Ok(one_size.is_some() && one_size == other_size && begins(one, other)?)
}

/// Whether `whole` starts with all of `part`. Two files that differ are told
/// apart at the first block that does.
pub(super) fn begins(whole: &Path, part: &Path) -> io::Result<bool> {
    let open = |path: &Path| {
        if fs::symlink_metadata(path)?.is_file() {
            fs::File::open(path).map(io::BufReader::new)
        } else {
            Err(io::Error::other("not a file"))
        }
    };
    let (mut whole, mut part) = (open(whole)?, open(part)?);
    loop {
        let ours = part.fill_buf()?;
        if ours.is_empty() {
            return Ok(true);
        }
        let theirs = whole.fill_buf()?;
        let read = ours.len().min(theirs.len());
        if read == 0 || ours.iter().zip(theirs).any(|(ours, theirs)| ours != theirs) {
            return Ok(false);
        }
        part.consume(read);
        whole.consume(read);
    }
}

pub(super) fn modified_ms(path: &Path) -> Option<i64> {
    let since = fs::symlink_metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?;
    i64::try_from(since.as_millis()).ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    const STAMP: &str = "1770000000-1";

    fn folder(journal: &Path, place: &str, files: &[&str]) -> String {
        let id = "0123456789abcdef".repeat(2);
        let name = format!("{OFFLOAD}/{place}tmp-offload-{id}{SET_ASIDE_MARKER}{STAMP}");
        fs::create_dir_all(journal.join(&name)).unwrap();
        for file in files {
            fs::write(journal.join(&name).join(file), file).unwrap();
        }
        name
    }

    #[test]
    fn a_restore_left_the_files_it_set_aside_and_nothing_else() {
        let journal = tempfile::tempdir().unwrap();
        let journal = journal.path();
        assert_eq!(set_aside_here(journal).unwrap(), Vec::<String>::new());
        let original = folder(
            journal,
            "20260101.laptop.",
            &[REMOVAL_ORIGINAL_LEAF, REMOVAL_RECORD_LEAF],
        );
        let copy = folder(journal, "", &["audio.flac"]);
        folder(journal, "20260102.", &[]);
        // A line cut from the record, a restore's own record, and a folder an
        // operator moved.
        let offload = journal.join(OFFLOAD);
        for name in ["20260101", "restore-intents.0123"] {
            let cut = format!("{name}{SET_ASIDE_MARKER}{STAMP}-cut.txt");
            fs::write(offload.join(cut), "line").unwrap();
        }
        fs::create_dir(offload.join(format!("parent-loss{SET_ASIDE_MARKER}{STAMP}"))).unwrap();
        assert_eq!(
            set_aside_here(journal).unwrap(),
            [
                format!("{original}/{REMOVAL_ORIGINAL_LEAF}"),
                format!("{copy}/audio.flac"),
            ]
        );
        // One that holds more than files can't be told, and it isn't nothing.
        fs::create_dir(journal.join(&copy).join("more")).unwrap();
        assert!(set_aside_here(journal).unwrap().contains(&copy));
    }

    #[test]
    fn only_a_name_a_restore_gives_says_where_a_backup_may_hold_it() {
        let own = format!("tmp-offload-{}", "0123456789abcdef".repeat(2));
        let last = format!("{own}{SET_ASIDE_MARKER}{STAMP}");
        for (place, before) in [
            ("20260101.laptop.", Some("chronicle/20260101/laptop/.")),
            (
                "20260101.import.audio.",
                Some("chronicle/20260101/import.audio/."),
            ),
            ("20260101.", Some("chronicle/20260101/.")),
            ("", None),
        ] {
            let name = format!("{place}{last}");
            let mut places = vec![format!("{OFFLOAD}/{name}")];
            places.extend(before.map(|before| format!("{before}{own}")));
            assert_eq!(set_aside_places(&name), Some(places));
        }
        for place in [
            "../",
            "20260101/laptop.",
            "20260101..",
            "20260101....",
            "20260101..trash.",
            "...",
            "health.offload.",
            "2026010.laptop.",
            ".",
        ] {
            assert_eq!(set_aside_places(&format!("{place}{last}")), None, "{place}");
        }
        for name in [
            "",
            "..",
            &own,
            "20260101.jsonl",
            "20260101.wedged-1-cut.txt",
        ] {
            assert_eq!(set_aside_places(name), None, "{name}");
        }
    }
}
