// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pictures an export holds beside its posts. The review reads only the start
//! of each one. Confirming copies it into the private segment, where the reader
//! that handles email attachments finds it once the segment is published.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};
use solstone_core_format::content::segment_items::{
    AttachmentInput, AttachmentStateRecord, INPUT_FILE, ITEMS_DIR, PICTURES_FILE, PicturesFile,
    STATE_FILE, SegmentPicture, chat_stream, raw_attachment_filename,
};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
use zip::ZipArchive;
use zip::result::ZipError;

use super::archive::{Export, safe_path};
use super::invalid;
use crate::attachment::MAX_FILE_BYTES;
use crate::nofollow_open::open_regular_file;

/// The most brought in with one five-minute segment, which is read and thought
/// about as a whole.
pub(crate) const MAX_PER_SEGMENT: usize = 20;

/// One picture to copy when the import is confirmed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlannedPicture {
    pub day: String,
    pub segment: String,
    pub id: String,
    pub name: String,
    pub mime: &'static str,
    pub sender: String,
    /// The entry in the segment's text, or the message in the chat, that it
    /// belongs to.
    pub post: usize,
    pub size: u64,
    crc: u32,
    #[serde(skip)]
    index: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    pub added: usize,
    /// More than one segment takes.
    pub over: usize,
    /// Named by a post or message, and not to be had.
    pub missing: usize,
    /// Not in this ZIP, and would come in from another one of the same export.
    pub elsewhere: usize,
    /// Too large, moving, damaged or not a picture.
    pub unusable: usize,
}

impl Counts {
    /// The same counts for pictures that no other ZIP could bring in.
    pub fn settled(mut self) -> Self {
        self.missing += std::mem::take(&mut self.elsewhere);
        self
    }

    pub fn add(&mut self, other: Self) {
        self.added += other.added;
        self.over += other.over;
        self.missing += other.missing;
        self.elsewhere += other.elsewhere;
        self.unusable += other.unusable;
    }
}

/// Where a segment's next picture goes.
pub(crate) struct Slot<'a> {
    pub import_id: &'a str,
    pub stream: &'a str,
    pub day: &'a str,
    pub segment: &'a str,
    pub post: usize,
    pub name: &'a str,
    pub sender: &'a str,
    /// Pictures this segment already takes.
    pub taken: usize,
}

pub(super) fn is_video(uri: &str) -> bool {
    let name = uri.split(['?', '#']).next().unwrap_or_default();
    name.rsplit_once('.').is_some_and(|(_, extension)| {
        matches!(
            extension.to_ascii_lowercase().as_str(),
            "mp4" | "mov" | "m4v" | "webm" | "mp3" | "m4a" | "aac" | "wav" | "ogg"
        )
    })
}

/// How many of these are pictures, going by their names.
pub(super) fn named(media: &[String]) -> usize {
    media.iter().filter(|uri| !is_video(uri)).count()
}

/// The path of a picture that another ZIP of the same export could hold. Web
/// addresses and "Failed to download media" are no such path, and an encrypted
/// chat's `./media/` paths repeat between downloads.
pub(super) fn elsewhere(uri: &str) -> Option<&str> {
    (uri.contains('/') && !uri.contains("://") && !is_video(uri) && safe_path(uri)).then_some(uri)
}

/// The kind of still picture these bytes begin, if it is one the reader takes.
fn still(size: u64, mut start: impl FnMut(u64) -> io::Result<Vec<u8>>) -> Option<&'static str> {
    let head = start(32).ok()?;
    if head.starts_with(b"\xff\xd8\xff") {
        return Some("image/jpeg");
    }
    if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if head.len() >= 12 && head.starts_with(b"RIFF") && &head[8..12] == b"WEBP" {
        // Bit 1 of the extended header's flags says that it moves.
        let moves = head.len() > 20 && &head[12..16] == b"VP8X" && head[20] & 0b10 != 0;
        return (!moves).then_some("image/webp");
    }
    if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
        let whole = start(size).ok()?;
        return crate::attachment::is_still_gif(&whole).then_some("image/gif");
    }
    None
}

/// A picture the reader takes, by its place in the ZIP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Usable {
    /// Its place among the files its post or message names.
    place: usize,
    mime: &'static str,
    size: u64,
    crc: u32,
    index: usize,
}

/// Classify an archive member the chat reader already read through its CRC.
pub(crate) fn checked_picture(index: usize, crc: u32, bytes: &[u8]) -> Option<Usable> {
    let size = bytes.len() as u64;
    let mime = still(size, |limit| {
        Ok(bytes[..bytes.len().min(limit as usize)].to_vec())
    })?;
    Some(Usable {
        place: 0,
        mime,
        size,
        crc,
        index,
    })
}

/// Check a still named by its position in a validated chat archive.
pub(crate) fn zip_picture(
    zip: &mut ZipArchive<File>,
    index: usize,
    place: usize,
) -> Option<Usable> {
    let entry = zip.by_index_raw(index).ok()?;
    let (size, crc) = (entry.size(), entry.crc32());
    drop(entry);
    if size == 0 || size > MAX_FILE_BYTES as u64 {
        return None;
    }
    let mime = still(size, |limit| {
        let mut bytes = Vec::new();
        zip.by_index(index)?.take(limit).read_to_end(&mut bytes)?;
        Ok(bytes)
    })?;
    Some(Usable {
        place,
        mime,
        size,
        crc,
        index,
    })
}

/// Which of these files can be brought in, and how many pictures cannot.
pub(crate) fn usable(export: &mut Export, media: &[String]) -> (Vec<Usable>, Counts) {
    let mut out = Vec::new();
    let mut counts = Counts::default();
    for (place, uri) in media.iter().enumerate() {
        if is_video(uri) {
            continue;
        }
        let Some(member) = export.member(uri) else {
            if elsewhere(uri).is_some() {
                counts.elsewhere += 1;
            } else {
                counts.missing += 1;
            }
            continue;
        };
        let kind = (member.size > 0 && member.size <= MAX_FILE_BYTES as u64)
            .then(|| still(member.size, |limit| export.start(&member, limit)))
            .flatten();
        let Some(mime) = kind else {
            counts.unusable += 1;
            continue;
        };
        out.push(Usable {
            place,
            mime,
            size: member.size,
            crc: member.crc,
            index: member.index,
        });
    }
    (out, counts)
}

/// Put pictures in a segment, up to the most it takes.
pub(crate) fn place(pictures: &[Usable], slot: &Slot<'_>) -> (Vec<PlannedPicture>, Counts) {
    let room = MAX_PER_SEGMENT.saturating_sub(slot.taken);
    let out: Vec<_> = pictures
        .iter()
        .take(room)
        .map(|picture| {
            let mut hash = Sha256::new();
            for part in [slot.import_id, slot.stream, slot.day, slot.segment] {
                hash.update(part.as_bytes());
                hash.update([0]);
            }
            hash.update(format!("{}\0{}", slot.post, picture.place));
            PlannedPicture {
                day: slot.day.to_owned(),
                segment: slot.segment.to_owned(),
                id: format!("{:x}", hash.finalize()),
                name: slot.name.to_owned(),
                mime: picture.mime,
                sender: slot.sender.to_owned(),
                post: slot.post,
                size: picture.size,
                crc: picture.crc,
                index: picture.index,
            }
        })
        .collect();
    let counts = Counts {
        added: out.len(),
        over: pictures.len() - out.len(),
        ..Counts::default()
    };
    (out, counts)
}

/// Choose the pictures one record brings in.
pub(super) fn choose(
    export: &mut Export,
    media: &[String],
    slot: &Slot<'_>,
) -> (Vec<PlannedPicture>, Counts) {
    let (found, mut counts) = usable(export, media);
    let (out, placed) = place(&found, slot);
    counts.add(placed);
    (out, counts)
}

enum Copied {
    Whole,
    Damaged,
}

/// Copy one member in pieces. A damaged one is reported; a failed write is an error.
fn copy_out(zip: &mut ZipArchive<File>, picture: &PlannedPicture, to: &Path) -> io::Result<Copied> {
    let mut entry = match zip.by_index(picture.index) {
        Ok(entry) if entry.size() == picture.size && entry.crc32() == picture.crc => entry,
        Ok(_) => return Err(invalid("export picture changed")),
        Err(ZipError::Io(error)) if error.raw_os_error().is_some() => return Err(error),
        Err(_) => return Ok(Copied::Damaged),
    };
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(to)?;
    let mut buffer = vec![0u8; 64 * 1024];
    let mut left = picture.size;
    loop {
        // Reading to the end is what checks the member against its CRC.
        let read = match entry.read(&mut buffer) {
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            // The disk failed, not the picture: the import can be tried again.
            Err(error) if error.raw_os_error().is_some() => return Err(error),
            Err(_) => return Ok(Copied::Damaged),
        };
        if read == 0 {
            break;
        }
        let Some(rest) = left.checked_sub(read as u64) else {
            return Ok(Copied::Damaged);
        };
        left = rest;
        file.write_all(&buffer[..read])?;
    }
    file.sync_all()?;
    Ok(if left == 0 {
        Copied::Whole
    } else {
        Copied::Damaged
    })
}

fn put<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    atomic_replace(
        path,
        &serde_json::to_vec(value)?,
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(io::Error::other)
}

fn private_directory(path: &Path) -> io::Result<()> {
    solstone_core_journal_io::create_directory_with_mode(path, 0o700).map_err(io::Error::other)
}

/// Left free after the pictures are copied.
pub(super) const SPARE_BYTES: u64 = 256 * 1024 * 1024;

#[cfg(unix)]
pub(super) fn available_bytes(path: &Path) -> io::Result<u64> {
    let stat = nix::sys::statvfs::statvfs(path).map_err(io::Error::from)?;
    #[allow(
        clippy::unnecessary_cast,
        reason = "fsblkcnt_t is 32-bit on macOS and 64-bit on Linux"
    )]
    let blocks = stat.blocks_available() as u64;
    #[allow(
        clippy::unnecessary_cast,
        reason = "the fragment size is c_ulong, which differs by platform"
    )]
    let fragment = stat.fragment_size() as u64;
    Ok(blocks.saturating_mul(fragment))
}

#[cfg(windows)]
pub(super) fn available_bytes(path: &Path) -> io::Result<u64> {
    solstone_core_journal_io::windows_available_disk_bytes(path)
}

/// Whether the journal's disk can take these pictures.
pub fn pictures_fit(journal: &Path, bytes: u64) -> io::Result<bool> {
    Ok(bytes == 0 || available_bytes(journal)? >= bytes.saturating_add(SPARE_BYTES))
}

/// Put the chosen pictures into their private segments below `chronicle`.
pub fn stage(
    archive: &Path,
    pictures: &[PlannedPicture],
    chronicle: &Path,
    stream: &str,
) -> io::Result<()> {
    if pictures.is_empty() {
        return Ok(());
    }
    let mut zip = ZipArchive::new(open_regular_file(archive)?)?;
    let mut lists: BTreeMap<(&str, &str), Vec<SegmentPicture>> = BTreeMap::new();
    for picture in pictures {
        let segment = chronicle
            .join(&picture.day)
            .join(stream)
            .join(&picture.segment);
        let raw = raw_attachment_filename(&picture.id, "", picture.mime)
            .ok_or_else(|| invalid("invalid picture"))?;
        let item = segment.join(ITEMS_DIR).join(&picture.id);
        private_directory(&item)?;
        let raw = segment.join(raw);
        match copy_out(&mut zip, picture, &raw)? {
            Copied::Whole => put(
                &item.join(INPUT_FILE),
                &AttachmentInput {
                    name: picture.name.clone(),
                    mime: picture.mime.to_owned(),
                    keep_original: false,
                },
            )?,
            Copied::Damaged => {
                match fs::remove_file(&raw) {
                    Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                    _ => {}
                }
                put(
                    &item.join(STATE_FILE),
                    &AttachmentStateRecord {
                        state: "failed".to_owned(),
                        settled: true,
                        reason: Some("unreadable".to_owned()),
                        keep_original: Some(false),
                        ..Default::default()
                    },
                )?;
            }
        }
        lists
            .entry((&picture.day, &picture.segment))
            .or_default()
            .push(SegmentPicture {
                attachment_id: picture.id.clone(),
                name: picture.name.clone(),
                mime: picture.mime.to_owned(),
                sender: picture.sender.clone(),
                post: picture.post,
            });
    }
    // A chat's rows already say which pictures are whose.
    if chat_stream(stream) {
        return Ok(());
    }
    for ((day, segment), pictures) in lists {
        put(
            &chronicle
                .join(day)
                .join(stream)
                .join(segment)
                .join(PICTURES_FILE),
            &PicturesFile { pictures },
        )?;
    }
    Ok(())
}
