// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use sha2::{Digest, Sha256};
use zip::ZipArchive;

use super::{Report, invalid};
use crate::facebook::pictures::{Usable, zip_picture};
use crate::nofollow_open::open_regular_file;

const TEXT_LIMIT: u64 = 32 * 1024 * 1024;
const ZIP_LIMIT: u64 = 4 * 1024 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Media {
    zip: Option<ZipArchive<File>>,
    siblings: BTreeMap<String, usize>,
    seen: BTreeSet<usize>,
    files: usize,
    cache: BTreeMap<usize, Option<(Usable, String)>>,
}

pub(super) fn open(path: &Path) -> io::Result<(String, Media)> {
    let mut file = open_regular_file(path)?;
    if file.metadata()?.len() > ZIP_LIMIT {
        return Err(invalid());
    }
    let mut head = [0; 4];
    file.read_exact(&mut head)?;
    let mut media = Media::default();
    let mut bytes = Vec::new();
    if head == *b"PK\x03\x04" {
        let zip = ZipArchive::new(file).map_err(|_| invalid())?;
        if zip.len() > 100_000 {
            return Err(invalid());
        }
        let (mut zip, names) = crate::zip_names::prove_open_zip(zip).map_err(|_| invalid())?;
        let mut text = None;
        let mut total = 0u64;
        for (i, name) in names.iter().enumerate() {
            let entry = zip.by_index(i)?;
            total = total.saturating_add(entry.size());
            if total > 2 * ZIP_LIMIT
                || entry.enclosed_name().is_none()
                || name.contains(['\\', '\0'])
                || name
                    .trim_end_matches('/')
                    .split('/')
                    .any(|s| matches!(s, "" | "." | ".."))
                || entry
                    .unix_mode()
                    .is_some_and(|mode| !matches!(mode & 0o170_000, 0 | 0o100_000 | 0o040_000))
            {
                return Err(invalid());
            }
            if entry.is_dir() {
                continue;
            }
            media.files += 1;
            if name.to_ascii_lowercase().ends_with(".txt") && text.replace(i).is_some() {
                return Err(invalid());
            }
        }
        let index = text.ok_or_else(invalid)?;
        media.files -= 1;
        let folder = names[index].rsplit_once('/').map(|(p, _)| p);
        for (i, name) in names.iter().enumerate() {
            let (parent, leaf) = name
                .rsplit_once('/')
                .map_or((None, name.as_str()), |(p, l)| (Some(p), l));
            if i != index && parent == folder && !leaf.is_empty() {
                media.siblings.insert(leaf.to_owned(), i);
            }
        }
        zip.by_index(index)?
            .take(TEXT_LIMIT + 1)
            .read_to_end(&mut bytes)?;
        media.zip = Some(zip);
    } else {
        bytes.extend(head);
        file.take(TEXT_LIMIT - 3).read_to_end(&mut bytes)?;
    }
    if bytes.len() as u64 > TEXT_LIMIT {
        return Err(invalid());
    }
    let text = solstone_core_import::triage::decode_text(&bytes)
        .ok_or_else(invalid)?
        .into_owned();
    Ok((text, media))
}

impl Media {
    pub fn unused(&self) -> usize {
        self.files - self.seen.len()
    }

    pub fn picture(
        &mut self,
        name: &str,
        selected: bool,
        report: &mut Report,
    ) -> io::Result<Option<(Usable, String)>> {
        let Some(&index) = self.siblings.get(name) else {
            if name.is_empty() {
                report.omitted += 1
            } else if photo(name) {
                report.missing += 1
            } else {
                report.other += 1
            }
            return Ok(None);
        };
        self.seen.insert(index);
        if !photo(name) || !selected {
            report.other += 1;
            return Ok(None);
        }
        let zip = self.zip.as_mut().ok_or_else(invalid)?;
        if let std::collections::btree_map::Entry::Vacant(slot) = self.cache.entry(index) {
            let mut verified = None;
            if let Some(picture) = zip_picture(zip, index, 0) {
                let entry = zip.by_index(index)?;
                let size = entry.size();
                let mut hash = Sha256::new();
                // Read through EOF so a CRC failure can't earn a receipt.
                match io::copy(&mut entry.take(size + 1), &mut hash) {
                    Ok(read) if read == size => {
                        verified = Some((picture, format!("{:x}", hash.finalize())))
                    }
                    Err(e) if e.raw_os_error().is_some() => return Err(e),
                    _ => (),
                }
            }
            slot.insert(verified);
        }
        let result = self.cache[&index].clone();
        if result.is_none() {
            report.unusable += 1;
        }
        Ok(result)
    }
}

fn photo(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpg" | "jpeg" | "png" | "webp" | "gif"
        )
    }) && !name.starts_with("STK-")
        && !name.contains("-STICKER-")
}
