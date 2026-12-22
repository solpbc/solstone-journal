// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Opens one export ZIP and reads what its manifest says about each note.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use jiff::Timestamp;
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;
use zip::ZipArchive;

use super::invalid;
use crate::nofollow_open::open_regular_file;
use crate::takeout::{Member, safe_path};

const MAX_ARCHIVE: u64 = 4 * 1024 * 1024 * 1024;
const MAX_READ: u64 = 8 * 1024 * 1024 * 1024;
const MAX_MEMBERS: usize = 100_000;
const MAX_MANIFEST: u64 = 64 * 1024 * 1024;
const MANIFEST: &str = "manifest.json";

/// One note as the manifest lists it.
#[derive(Debug)]
pub(super) struct Listed {
    pub path: String,
    pub title: String,
    pub created: Option<Timestamp>,
    pub modified: Option<Timestamp>,
    pub collections: Vec<String>,
}

pub struct Export {
    zip: ZipArchive<File>,
    /// Every readable file, by its path below the export's folder.
    pub(super) files: BTreeMap<String, Member>,
    pub(super) notes: Vec<Listed>,
    /// Files whose names can't be trusted, or that repeat another's in a
    /// different spelling. They are never opened, only counted.
    pub(super) refused: Vec<String>,
    /// Entries the manifest lists without naming a file.
    pub(super) unnamed: usize,
    /// Mem said it left something out.
    pub(super) incomplete: bool,
    remaining: u64,
}

/// A name as the export writes it, however the ZIP was packed again since.
pub(super) fn plain(name: &str) -> String {
    name.nfc().collect()
}

pub(super) fn has_extension(name: &str, extensions: &[&str]) -> bool {
    name.rsplit_once('.').is_some_and(|(_, extension)| {
        extensions
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    })
}

/// At the top, or in the one folder a ZIP packed again adds.
fn is_manifest(name: &str) -> bool {
    name.strip_suffix(MANIFEST)
        .is_some_and(|folder| folder.is_empty() || folder.find('/') == Some(folder.len() - 1))
}

fn time(note: &Value, key: &str) -> Option<Timestamp> {
    note[key].as_str()?.parse().ok()
}

/// A collection is its name, or an object that carries one.
fn collection(value: &Value) -> Option<String> {
    let name = value
        .as_str()
        .or_else(|| value["title"].as_str())
        .or_else(|| value["name"].as_str())?
        .trim();
    (!name.is_empty()).then(|| name.to_owned())
}

fn listed(note: &Value) -> Option<Listed> {
    Some(Listed {
        path: plain(note["path"].as_str()?),
        title: note["title"].as_str().unwrap_or_default().trim().to_owned(),
        created: time(note, "created_at"),
        modified: time(note, "modified_at"),
        collections: note["collections"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(collection)
            .collect(),
    })
}

fn decode(zip: &mut ZipArchive<File>, member: &Member, limit: u64) -> io::Result<Vec<u8>> {
    if member.size > limit {
        return Err(invalid("export file exceeds the read limit"));
    }
    let mut bytes = Vec::new();
    zip.by_index(member.index())?
        .take(member.size + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != member.size {
        return Err(invalid("export file length changed"));
    }
    Ok(bytes)
}

impl Export {
    /// `Ok(None)` when the ZIP is sound but is not a Mem export.
    pub fn open(path: &Path) -> io::Result<Option<Self>> {
        let file = open_regular_file(path)?;
        if file.metadata()?.len() > MAX_ARCHIVE {
            return Err(invalid("export ZIP exceeds the file limit"));
        }
        let zip = ZipArchive::new(file)?;
        if zip.len() > MAX_MEMBERS {
            return Err(invalid("export ZIP contains too many entries"));
        }
        if !zip.file_names().flatten().any(|name| is_manifest(&name)) {
            return Ok(None);
        }
        let (mut zip, names) = crate::zip_names::prove_open_zip(zip).map_err(invalid)?;
        let mut folders: Vec<&str> = names
            .iter()
            .filter(|name| is_manifest(name))
            .filter_map(|name| name.strip_suffix(MANIFEST))
            .collect();
        folders.sort_unstable();
        for folder in folders {
            let mut files = BTreeMap::new();
            let mut seen = BTreeSet::new();
            let mut refused = Vec::new();
            for (index, name) in names.iter().enumerate() {
                let Some(relative) = name.strip_prefix(folder) else {
                    continue;
                };
                let entry = zip.by_index(index)?;
                if entry.is_dir() {
                    continue;
                }
                if !seen.insert(relative) {
                    return Err(invalid("export ZIP names a file twice"));
                }
                // A title can put anything in a file name. Such a file is never
                // opened, and its note is counted as one that couldn't be read.
                if safe_path(relative)
                    && entry
                        .unix_mode()
                        .is_none_or(|mode| matches!(mode & 0o170_000, 0 | 0o100_000))
                    && !files.contains_key(&plain(relative))
                {
                    files.insert(plain(relative), Member::from_index(index, entry.size()));
                } else {
                    refused.push(plain(relative));
                }
            }
            let is_note = |path: &str| path.starts_with("notes/") && has_extension(path, &["md"]);
            if files
                .get(MANIFEST)
                .is_some_and(|member| member.size > MAX_MANIFEST)
                && files.keys().any(|path| is_note(path))
            {
                return Err(invalid("export manifest exceeds the read limit"));
            }
            let Some(manifest) = files
                .get(MANIFEST)
                .and_then(|member| decode(&mut zip, member, MAX_MANIFEST).ok())
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            else {
                continue;
            };
            let Some(rows) = manifest["notes"].as_array() else {
                continue;
            };
            let notes: Vec<Listed> = rows.iter().filter_map(listed).collect();
            if !notes.iter().any(|note| {
                is_note(&note.path)
                    && files.contains_key(&note.path)
                    && note.created.or(note.modified).is_some()
            }) {
                continue;
            }
            return Ok(Some(Self {
                zip,
                files,
                refused,
                unnamed: rows.len() - notes.len(),
                notes,
                incomplete: manifest["issues"]
                    .as_array()
                    .is_some_and(|issues| !issues.is_empty())
                    || manifest["status"]
                        .as_str()
                        .is_some_and(|status| !status.eq_ignore_ascii_case("complete")),
                remaining: MAX_READ,
            }));
        }
        Ok(None)
    }

    /// Decode one file whole, including its CRC, within its declared size.
    pub(super) fn bytes(&mut self, member: &Member, limit: u64) -> io::Result<Vec<u8>> {
        let bytes = decode(&mut self.zip, member, limit.min(self.remaining))?;
        self.remaining -= member.size;
        Ok(bytes)
    }
}

/// Recognize an export by a manifest that lists and dates a note in it.
pub fn claims_path(path: &Path) -> bool {
    let mut magic = [0u8; 4];
    open_regular_file(path)
        .and_then(|mut file| file.read_exact(&mut magic))
        .is_ok()
        && &magic == b"PK\x03\x04"
        && matches!(Export::open(path), Ok(Some(_)))
}
