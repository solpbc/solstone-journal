// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read a chosen product from a Takeout ZIP without extracting adjacent products.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use zip::ZipArchive;

use crate::nofollow_open::open_regular_file;

pub mod keep;
pub mod keep_plan;
pub mod plan;
pub mod youtube;

const MAX_ARCHIVE: u64 = 4 * 1024 * 1024 * 1024;
const MAX_EXPANDED: u64 = 8 * 1024 * 1024 * 1024;
const MAX_MEMBERS: usize = 100_000;

#[derive(Clone, Debug)]
pub struct Member {
    index: usize,
    pub size: u64,
    standalone: bool,
}

impl Member {
    /// A locator in a standalone product's own validated ZIP.
    pub fn from_index(index: usize, size: u64) -> Self {
        Self {
            index,
            size,
            standalone: true,
        }
    }

    pub fn index(&self) -> usize {
        self.index
    }
}

/// Product-relative names are case-sensitive, as they are in Google's export.
pub struct Archive {
    zip: ZipArchive<File>,
    members: BTreeMap<String, BTreeMap<String, Member>>,
    remaining: u64,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub(crate) fn safe_path(name: &str) -> bool {
    let bytes = name.as_bytes();
    let drive_path =
        bytes.first().is_some_and(u8::is_ascii_alphabetic) && bytes.get(1) == Some(&b':');
    !drive_path
        && !name.contains(['\\', '\0'])
        && !name.chars().any(char::is_control)
        && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

impl Archive {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = open_regular_file(path)?;
        if file.metadata()?.len() > MAX_ARCHIVE {
            return Err(invalid("Takeout ZIP exceeds the file limit"));
        }
        let zip = ZipArchive::new(file)?;
        if zip.len() > MAX_MEMBERS {
            return Err(invalid("Takeout ZIP contains too many entries"));
        }
        let (mut zip, names) =
            crate::zip_names::prove_open_zip(zip).map_err(|error| invalid(&error.to_string()))?;
        let mut members: BTreeMap<String, BTreeMap<String, Member>> = BTreeMap::new();
        for (index, name) in names.into_iter().enumerate() {
            let entry = zip.by_index(index)?;
            if !safe_path(name.strip_suffix('/').unwrap_or(&name))
                || entry
                    .unix_mode()
                    .is_some_and(|mode| !matches!(mode & 0o170000, 0 | 0o100000 | 0o040000))
            {
                return Err(invalid("invalid Takeout ZIP member"));
            }
            if entry.is_dir() {
                continue;
            }
            let relative = name.strip_prefix("Takeout/").unwrap_or(&name);
            let Some((product, leaf)) = relative.split_once('/') else {
                continue;
            };
            let group = members.entry(product.to_owned()).or_default();
            if group
                .insert(
                    leaf.to_owned(),
                    Member {
                        index,
                        size: entry.size(),
                        standalone: false,
                    },
                )
                .is_some()
            {
                return Err(invalid("ambiguous Takeout ZIP member"));
            }
        }
        Ok(Self {
            zip,
            members,
            remaining: MAX_EXPANDED,
        })
    }

    pub fn products(&self) -> impl Iterator<Item = &str> {
        self.members.keys().map(String::as_str)
    }

    pub fn members(&self, product: &str) -> Option<&BTreeMap<String, Member>> {
        self.members.get(product)
    }

    /// Read and verify an entire bounded member, including its final CRC check.
    /// The aggregate bound applies to actual decoded bytes across all handlers.
    pub fn read(&mut self, member: &Member, limit: u64) -> io::Result<Vec<u8>> {
        if member.standalone {
            return Err(invalid("member belongs to a standalone product"));
        }
        let admitted = limit.min(self.remaining);
        if member.size > admitted {
            return Err(invalid("Takeout member exceeds the read limit"));
        }
        // Charge the admitted work before decompression, including a corrupt member.
        self.remaining -= member.size;
        let mut out = Vec::new();
        self.zip
            .by_index(member.index)?
            .take(member.size + 1)
            .read_to_end(&mut out)?;
        if out.len() as u64 != member.size {
            return Err(invalid("Takeout member length changed"));
        }
        Ok(out)
    }
}

pub fn claims_path(path: &Path) -> bool {
    // Shared upload snapshots may have an opaque filename.
    let mut magic = [0u8; 4];
    if open_regular_file(path)
        .and_then(|mut f| f.read_exact(&mut magic))
        .is_err()
        || &magic != b"PK\x03\x04"
    {
        return false;
    }
    let Ok(mut archive) = Archive::open(path) else {
        return false;
    };
    keep::claims(&mut archive) || crate::old_blogs::claims_blogger(&mut archive)
}

/// Only names in the export are passed to a handler; there is no filesystem join.
pub fn other_products(archive: &Archive, selected: &[&str]) -> BTreeSet<String> {
    archive
        .products()
        .filter(|name| !selected.contains(name) && *name != "__MACOSX")
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zip_names::fixtures::{ascii, build_zip};
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn fixture(files: &[(&str, &[u8])]) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(&build_zip(
            &files
                .iter()
                .map(|(name, data)| ascii(name, data))
                .collect::<Vec<_>>(),
        ))
        .unwrap();
        file
    }

    #[test]
    fn opaque_zip_names_need_a_supported_product_and_note_shape() {
        let note =
            br#"{"title":"saved","isArchived":false,"createdTimestampUsec":1500000000000000}"#;
        assert!(claims_path(fixture(&[("Keep/file.json", note)]).path()));
        assert!(!claims_path(fixture(&[("Other/file.json", note)]).path()));
        assert!(!claims_path(
            fixture(&[("Keep/file.json", br#"{"title":"other json"}"#)]).path()
        ));
        assert!(!claims_path(
            fixture(&[(
                "Keep/file.json",
                br#"{"title":"not a note","isArchived":"no"}"#
            )])
            .path()
        ));
        assert!(
            Archive::open(
                fixture(&[("Keep/file.json", note), ("Takeout/Keep/file.json", note)]).path()
            )
            .is_err()
        );
    }

    #[test]
    fn bounded_member_opens_apply_to_product_bytes_and_their_own_container() {
        let file = fixture(&[
            ("Takeout/Keep/note.json", b"note"),
            ("Takeout/Photos/photo", b"unselected"),
        ]);
        let mut archive = Archive::open(file.path()).unwrap();
        let member = archive.members("Keep").unwrap()["note.json"].clone();
        assert!(archive.read(&member, 3).is_err());
        assert!(
            archive
                .read(&Member::from_index(member.index(), member.size), 4)
                .is_err()
        );
        assert_eq!(archive.read(&member, 4).unwrap(), b"note");
        archive.remaining = 2;
        assert!(archive.read(&member, 4).is_err());
    }
}
