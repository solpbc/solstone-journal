// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Telegram Desktop writes a folder. Only a ZIP explicitly supplied by its
//! owner grants access to anything beside the JSON.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Seek};
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use super::invalid;
use crate::attachment::MAX_FILE_BYTES;
use crate::facebook::pictures::{self, Usable};
use crate::nofollow_open::open_regular_file;

const MAX_JSON: u64 = 128 * 1024 * 1024;
const MAX_ARCHIVE: u64 = 4 * 1024 * 1024 * 1024;
const MAX_EXPANDED: u64 = 8 * 1024 * 1024 * 1024;

pub(super) struct Media {
    zip: ZipArchive<File>,
    members: BTreeMap<String, usize>,
    remaining: u64,
    outside: usize,
}

fn read(input: impl Read, size: u64) -> io::Result<Value> {
    if size > MAX_JSON {
        return Err(invalid("Telegram JSON exceeds the read limit"));
    }
    let mut raw = Vec::new();
    input.take(size + 1).read_to_end(&mut raw)?;
    if raw.len() as u64 != size {
        return Err(invalid("Telegram file length changed"));
    }
    serde_json::from_slice(raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&raw))
        .map_err(|_| super::format_error())
}

fn safe(name: &str) -> bool {
    !name.contains(['\\', ':'])
        && !name.chars().any(char::is_control)
        && name
            .trim_end_matches('/')
            .split('/')
            .all(|s| !matches!(s, "" | "." | ".."))
}

pub(super) fn open(path: &Path) -> io::Result<(Value, Option<Media>)> {
    let mut file = open_regular_file(path)?;
    let size = file.metadata()?.len();
    if size > MAX_ARCHIVE {
        return Err(invalid("Telegram archive exceeds the size limit"));
    }
    let mut head = [0; 4];
    file.read_exact(&mut head)
        .map_err(|_| super::format_error())?;
    file.rewind()?;
    if &head != b"PK\x03\x04" {
        return Ok((read(file, size)?, None));
    }
    let zip = ZipArchive::new(file)?;
    if zip.len() > 100_000 {
        return Err(invalid("too many Telegram ZIP members"));
    }
    let (mut zip, names) = crate::zip_names::prove_open_zip(zip)
        .map_err(|_| invalid("unsafe or repeated ZIP names"))?;
    let mut roots = names
        .iter()
        .enumerate()
        .filter(|(_, n)| n.rsplit('/').next() == Some("result.json"));
    let (Some((index, name)), None) = (roots.next(), roots.next()) else {
        return Err(super::format_error());
    };
    let prefix = name.strip_suffix("result.json").unwrap();
    let mut members = BTreeMap::new();
    let mut outside = 0;
    for (i, name) in names.iter().enumerate() {
        let entry = zip.by_index_raw(i)?;
        if !safe(name)
            || entry
                .unix_mode()
                .is_some_and(|mode| !matches!(mode & 0o170_000, 0 | 0o100_000 | 0o040_000))
        {
            return Err(invalid("unsafe Telegram ZIP member"));
        }
        if !entry.is_dir() && i != index {
            if let Some(relative) = name.strip_prefix(prefix) {
                members.insert(relative.to_owned(), i);
            } else {
                outside += 1;
            }
        }
    }
    let entry = zip.by_index(index)?;
    let len = entry.size();
    Ok((
        read(entry, len)?,
        Some(Media {
            zip,
            members,
            remaining: MAX_EXPANDED - len,
            outside,
        }),
    ))
}

impl Media {
    pub(super) fn extra(&self, refs: &std::collections::BTreeSet<&str>) -> usize {
        self.outside
            + self
                .members
                .keys()
                .filter(|k| !refs.contains(k.as_str()))
                .count()
    }

    /// Read through the CRC before recording a picture as present. A later
    /// export can then supply a picture that was damaged in this one.
    pub(super) fn picture(
        &mut self,
        path: &str,
        counts: &mut pictures::Counts,
    ) -> io::Result<Option<(Usable, String)>> {
        let Some(&index) = self.members.get(path).filter(|_| safe(path)) else {
            counts.missing += 1;
            return Ok(None);
        };
        let entry = self.zip.by_index_raw(index)?;
        let (size, crc) = (entry.size(), entry.crc32());
        drop(entry);
        if !reserve(&mut self.remaining, size) {
            counts.unusable += 1;
            return Ok(None);
        }
        let mut bytes = Vec::new();
        if let Ok(entry) = self.zip.by_index(index) {
            // Read past the declared end to check length and CRC. The still
            // check and receipt digest share these bytes, including for GIFs.
            match entry.take(size + 1).read_to_end(&mut bytes) {
                Ok(n) if n as u64 == size => {
                    if let Some(pic) = pictures::checked_picture(index, crc, &bytes) {
                        return Ok(Some((pic, format!("{:x}", Sha256::digest(&bytes)))));
                    }
                }
                Err(e) if e.raw_os_error().is_some() => return Err(e),
                _ => {}
            }
        }
        counts.unusable += 1;
        Ok(None)
    }
}

// A picture that cannot come in must never cost its message the caption.
fn reserve(remaining: &mut u64, size: u64) -> bool {
    if size == 0 || size > MAX_FILE_BYTES as u64 || size > *remaining {
        return false;
    }
    *remaining -= size;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telegram_ineligible_pictures_do_not_exhaust_the_read_budget() {
        let mut remaining = MAX_FILE_BYTES as u64 + 10;
        assert!(!reserve(&mut remaining, MAX_FILE_BYTES as u64 + 1));
        assert!(reserve(&mut remaining, MAX_FILE_BYTES as u64));
        assert!(!reserve(&mut remaining, 11));
        assert!(reserve(&mut remaining, 10));
        assert_eq!(remaining, 0);
    }
}
