// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Facebook splits a large export into several ZIPs that name each other's
//! files. This puts the pictures from one more ZIP beside the posts and chats
//! that name them, in a new file. Neither ZIP is changed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

use jiff::{Timestamp, tz::TimeZone};
use solstone_core_import::held::ENCRYPTED_MESSENGER;
use solstone_core_journal_io::available_disk_bytes;
use zip::{CompressionMethod, ZipArchive, ZipWriter, result::ZipError, write::SimpleFileOptions};

use super::archive::{
    Export, MAX_ARCHIVE, MAX_MEMBERS, below_activity, encrypted_folder, holds_records, safe_path,
};
use super::pictures::{SPARE_BYTES, elsewhere};
use super::plan::chosen_day;
use crate::attachment::MAX_FILE_BYTES;
use crate::chats::Selection;
use crate::nofollow_open::open_regular_file;

/// Why one more ZIP made no new file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotCombined {
    /// It cannot be read as a ZIP.
    Unreadable,
    /// It holds posts, chats or other records, so it is an import of its own.
    HoldsRecords,
    /// It is the separate download of encrypted chats, which is not offered yet.
    EncryptedChats,
    /// Its files sit in two folders that both match.
    SeveralFolders,
    /// The two together are larger than one import can be.
    TooLarge,
    NoSpace,
    /// Every picture it has for these posts and chats is already there.
    AlreadyThere,
    /// None of its pictures go with these posts and chats.
    NoneWanted,
}

/// Every picture the posts and chats name, inside the chosen days.
fn wanted(
    export: &mut Export,
    selection: &Selection,
    zone: &TimeZone,
) -> io::Result<BTreeSet<String>> {
    let from = chosen_day(selection, "from")?;
    let through = chosen_day(selection, "through")?;
    let chosen = |at: Option<Timestamp>| {
        at.is_some_and(|at| {
            let day = at.to_zoned_datetime(zone.clone()).date();
            from.is_none_or(|from| day >= from) && through.is_none_or(|through| day <= through)
        })
    };
    let posts = super::read(export)?.records;
    let named = super::messages::read(export, i64::MAX, false).named;
    Ok(posts
        .iter()
        .filter(|post| chosen(Timestamp::from_second(post.at).ok()))
        .flat_map(|post| &post.media)
        .chain(
            named
                .iter()
                .filter(|(at, _)| chosen(Timestamp::from_millisecond(*at).ok()))
                .map(|(_, uri)| uri),
        )
        .filter_map(|uri| elsewhere(uri).map(str::to_owned))
        .collect())
}

/// A ZIP with every name in it, in order.
type Opened = (ZipArchive<File>, Vec<String>);

/// Open the ZIP being added. Its names are proved as an export's are.
fn open_added(path: &Path) -> io::Result<Result<Opened, NotCombined>> {
    let file = open_regular_file(path)?;
    if file.metadata()?.len() > MAX_ARCHIVE {
        return Ok(Err(NotCombined::TooLarge));
    }
    let zip = match ZipArchive::new(file) {
        Ok(zip) => zip,
        Err(ZipError::Io(error)) if error.raw_os_error().is_some() => return Err(error),
        Err(_) => return Ok(Err(NotCombined::Unreadable)),
    };
    if zip.len() > MAX_MEMBERS {
        return Ok(Err(NotCombined::TooLarge));
    }
    Ok(crate::zip_names::prove_open_zip(zip).map_err(|_| NotCombined::Unreadable))
}

/// The parts of a name that a wanted path could be, with the folder before each.
fn below(name: &str) -> impl Iterator<Item = (&str, &str)> {
    std::iter::once(0)
        .chain(name.match_indices('/').map(|(at, _)| at + 1))
        .map(|at| name.split_at(at))
}

/// Write `to`, which must not exist: everything in `waiting`, and the pictures
/// in `added` that its posts and chats name and it lacks. Gives how many were
/// added. When there is a reason not to, nothing is left at `to`.
pub fn combine(
    waiting: &Path,
    added: &Path,
    to: &Path,
    selection: &Selection,
    zone: &TimeZone,
) -> io::Result<Result<usize, NotCombined>> {
    let mut export = Export::open(waiting)?
        .filter(|export| export.refusal().is_none())
        .ok_or_else(|| super::invalid("waiting export cannot be read"))?;
    let (mut zip, names) = match open_added(added)? {
        Ok(opened) => opened,
        Err(reason) => return Ok(Err(reason)),
    };
    let encrypted = names.iter().all(|name| below_activity(name).is_none())
        && matches!(encrypted_folder(&mut zip, &names), Ok(Some(_)));
    if encrypted && ENCRYPTED_MESSENGER {
        return Ok(Err(NotCombined::EncryptedChats));
    }
    if encrypted || names.iter().any(|name| holds_records(name)) {
        return Ok(Err(NotCombined::HoldsRecords));
    }

    let wanted = wanted(&mut export, selection, zone)?;
    let mut folders = BTreeSet::new();
    let mut found = BTreeMap::new();
    for (index, name) in names.iter().enumerate() {
        if !safe_path(name) || name.ends_with('/') {
            continue;
        }
        for (folder, path) in below(name) {
            if wanted.contains(path) {
                folders.insert(folder);
                found.insert(path, index);
            }
        }
    }
    if folders.len() > 1 {
        return Ok(Err(NotCombined::SeveralFolders));
    }
    if found.is_empty() {
        return Ok(Err(NotCombined::NoneWanted));
    }
    found.retain(|path, _| export.member(path).is_none());
    if found.is_empty() {
        return Ok(Err(NotCombined::AlreadyThere));
    }

    let mut size = std::fs::metadata(waiting)?.len();
    for (path, index) in &found {
        let Ok(entry) = zip.by_index_raw(*index) else {
            return Ok(Err(NotCombined::Unreadable));
        };
        // Its name is written twice, each time beside a short header.
        let headers = 2 * (export.folder().len() + path.len()) as u64 + 512;
        size = size.saturating_add(entry.size().saturating_add(headers));
    }
    if size > MAX_ARCHIVE || export.len() + found.len() > MAX_MEMBERS {
        return Ok(Err(NotCombined::TooLarge));
    }
    // The review reads a copy of its own.
    let folder = to.parent().unwrap_or(to);
    if available_disk_bytes(folder)? < size.saturating_mul(2).saturating_add(SPARE_BYTES) {
        return Ok(Err(NotCombined::NoSpace));
    }

    let copied = write(waiting, &mut zip, &found, export.folder(), to);
    if !matches!(copied, Ok(1..)) {
        match std::fs::remove_file(to) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(match copied? {
        // What it has is damaged, so a good copy may be in another ZIP.
        0 => Err(NotCombined::Unreadable),
        pictures => Ok(pictures),
    })
}

fn write(
    waiting: &Path,
    zip: &mut ZipArchive<File>,
    found: &BTreeMap<&str, usize>,
    folder: &str,
    to: &Path,
) -> io::Result<usize> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(to)?;
    io::copy(&mut open_regular_file(waiting)?, &mut file)?;
    let mut out = ZipWriter::new_append(file)?;
    // Stored, since pictures are already compressed, and with nothing else that
    // the added ZIP says about them.
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .unix_permissions(0o600);
    let mut copied = 0;
    for (path, index) in found {
        if let Some(picture) = picture(zip, *index)? {
            out.start_file(format!("{folder}{path}"), options)?;
            out.write_all(&picture)?;
            copied += 1;
        }
    }
    out.finish()?.sync_all()?;
    if copied > 0 && !Export::open(to)?.is_some_and(|export| export.refusal().is_none()) {
        return Err(super::invalid("combined export cannot be read"));
    }
    Ok(copied)
}

/// A whole picture whose bytes match its CRC. The reader takes none larger than
/// [`MAX_FILE_BYTES`].
fn picture(zip: &mut ZipArchive<File>, index: usize) -> io::Result<Option<Vec<u8>>> {
    let entry = match zip.by_index(index) {
        Ok(entry) => entry,
        Err(ZipError::Io(error)) if error.raw_os_error().is_some() => return Err(error),
        Err(_) => return Ok(None),
    };
    let size = entry.size();
    let ordinary = entry
        .unix_mode()
        .is_none_or(|mode| matches!(mode & 0o170_000, 0 | 0o100_000));
    if !ordinary || size > MAX_FILE_BYTES as u64 {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    // Reading past the end is what checks the CRC.
    match entry.take(size + 1).read_to_end(&mut bytes) {
        Ok(read) => Ok((read as u64 == size).then_some(bytes)),
        Err(error) if error.raw_os_error().is_some() => Err(error),
        Err(_) => Ok(None),
    }
}
