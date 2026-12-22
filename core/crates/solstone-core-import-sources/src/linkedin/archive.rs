// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Opens one export ZIP. Only files named in [`FILES`], and articles, are ever
//! decoded: an export also holds sign-ins, receipts, identity papers and other
//! people's phone books.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use zip::ZipArchive;

use super::invalid;
use super::table::Table;
use crate::nofollow_open::open_regular_file;
use crate::takeout::safe_path;

const MAX_ARCHIVE: u64 = 4 * 1024 * 1024 * 1024;
const MAX_EXPANDED: u64 = 8 * 1024 * 1024 * 1024;
const MAX_MEMBERS: usize = 100_000;
const MAX_FILE: u64 = 256 * 1024 * 1024;
/// Enough of a file to find its header, past the note above `Connections.csv`.
const HEADER_BYTES: u64 = 64 * 1024;

/// What a file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Shape {
    Shares,
    Reposts,
    Comments,
    Article,
    RecommendationsGiven,
    RecommendationsReceived,
    Reactions,
    Votes,
    MemberFollows,
    CompanyFollows,
    EndorsementsGiven,
    EndorsementsReceived,
    Learning,
    JobApplications,
    SavedJobs,
    Connections,
    Events,
    Profile,
    Positions,
    Education,
    Certifications,
    Projects,
    Publications,
    Skills,
}

/// Every table this importer reads: its plain name, a column its header must
/// have, and what it holds.
pub(super) const FILES: &[(&str, &str, Shape)] = &[
    ("shares", "sharelink", Shape::Shares),
    ("instantreposts", "link", Shape::Reposts),
    ("comments", "message", Shape::Comments),
    ("recommendations given", "text", Shape::RecommendationsGiven),
    (
        "recommendations received",
        "text",
        Shape::RecommendationsReceived,
    ),
    ("reactions", "type", Shape::Reactions),
    ("votes", "optiontext", Shape::Votes),
    ("member follows", "fullname", Shape::MemberFollows),
    ("company follows", "organization", Shape::CompanyFollows),
    (
        "endorsement given info",
        "skill name",
        Shape::EndorsementsGiven,
    ),
    (
        "endorsement received info",
        "skill name",
        Shape::EndorsementsReceived,
    ),
    ("learning", "content title", Shape::Learning),
    ("job applications", "job title", Shape::JobApplications),
    ("saved jobs", "job title", Shape::SavedJobs),
    ("connections", "connected on", Shape::Connections),
    ("events", "event name", Shape::Events),
    ("profile", "headline", Shape::Profile),
    ("positions", "company name", Shape::Positions),
    ("education", "school name", Shape::Education),
    ("certifications", "authority", Shape::Certifications),
    ("projects", "title", Shape::Projects),
    ("publications", "publisher", Shape::Publications),
    ("skills", "name", Shape::Skills),
];

/// Files whose name and header together say this is LinkedIn's export.
const MARKERS: &[(&str, &[&str])] = &[
    ("connections", &["first name", "last name", "connected on"]),
    ("shares", &["date", "sharelink", "sharecommentary"]),
    ("messages", &["conversation id", "sender profile url"]),
];

#[derive(Debug)]
pub(super) struct Found {
    /// The file's name without its folder or the owner's member number.
    pub name: String,
    pub shape: Shape,
    pub column: &'static str,
    index: usize,
    size: u64,
}

pub struct Export {
    zip: ZipArchive<File>,
    pub(super) files: Vec<Found>,
    remaining: u64,
    pub(super) limit: u64,
    /// Messages or invitation notes are there, and were not opened.
    pub messages: bool,
    /// Files left unopened, messages apart.
    pub left: usize,
    /// Posts, comments or reactions are there, which only the full export has.
    pub activity: bool,
    /// More than one export in one ZIP.
    pub several: bool,
}

/// `Shares_90000001.csv` gives `shares`; `Receipts_v2.csv` gives `receipts v2`.
/// The number is the owner's member number and goes no further than this.
fn plain_name(file: &str) -> Option<(String, &str)> {
    let (stem, extension) = file.rsplit_once('.')?;
    let mut stem = stem.to_lowercase().replace('_', " ");
    if let Some((base, tail)) = stem.rsplit_once(' ')
        && !tail.is_empty()
        && tail.bytes().all(|b| b.is_ascii_digit())
        // Long applications are split into short numbered parts.
        && (tail.len() >= 5 || base == "job applications")
    {
        stem = base.to_owned();
    }
    Some((stem, extension))
}

fn split(path: &str) -> (&str, &str) {
    path.rfind('/')
        .map_or(("", path), |at| (&path[..=at], &path[at + 1..]))
}

fn is_article(relative: &str) -> bool {
    let relative = relative.to_ascii_lowercase();
    relative.starts_with("articles/") && relative.ends_with(".html")
}

impl Export {
    /// `Ok(None)` when the ZIP is sound but is not a LinkedIn export.
    pub fn open(path: &Path) -> io::Result<Option<Self>> {
        let file = open_regular_file(path)?;
        if file.metadata()?.len() > MAX_ARCHIVE {
            return Err(invalid("export ZIP exceeds the file limit"));
        }
        let zip = ZipArchive::new(file)?;
        if zip.len() > MAX_MEMBERS {
            return Err(invalid("export ZIP contains too many entries"));
        }
        let (mut zip, names) = crate::zip_names::prove_open_zip(zip).map_err(invalid)?;

        let mut folders = BTreeSet::new();
        for (index, name) in names.iter().enumerate() {
            let (folder, file) = split(name);
            let Some((stem, extension)) = plain_name(file) else {
                continue;
            };
            if !extension.eq_ignore_ascii_case("csv") {
                continue;
            }
            if let Some((_, columns)) = MARKERS.iter().find(|(known, _)| *known == stem)
                && has_header(&mut zip, index, columns)?
            {
                folders.insert(folder.to_owned());
            }
        }
        let Some(folder) = folders.first().cloned() else {
            return Ok(None);
        };

        let mut seen = BTreeSet::new();
        let mut found: BTreeMap<(Shape, String), Found> = BTreeMap::new();
        let (mut messages, mut left) = (false, 0);
        for (index, name) in names.iter().enumerate() {
            let entry = zip.by_index(index)?;
            if !safe_path(name.strip_suffix('/').unwrap_or(name))
                || !seen.insert(name.as_str())
                || entry
                    .unix_mode()
                    .is_some_and(|mode| !matches!(mode & 0o170_000, 0 | 0o100_000 | 0o040_000))
            {
                return Err(invalid("invalid export ZIP member"));
            }
            let Some(relative) = name.strip_prefix(&folder).filter(|_| !entry.is_dir()) else {
                continue;
            };
            let (stem, extension) =
                plain_name(split(relative).1).unwrap_or_else(|| (relative.to_lowercase(), ""));
            let known = FILES
                .iter()
                .find(|(known, _, _)| extension.eq_ignore_ascii_case("csv") && *known == stem);
            let (shape, column) = match known {
                Some((_, column, shape)) => (*shape, *column),
                None if is_article(relative) => (Shape::Article, ""),
                None => {
                    if matches!(stem.as_str(), "messages" | "invitations") {
                        messages = true;
                    } else {
                        left += 1;
                    }
                    continue;
                }
            };
            let name = if shape == Shape::Article {
                split(relative).1.to_owned()
            } else {
                format!("{stem}.csv")
            };
            found.insert(
                (shape, relative.to_owned()),
                Found {
                    name,
                    shape,
                    column,
                    index,
                    size: entry.size(),
                },
            );
        }
        let files: Vec<Found> = found.into_values().collect();
        Ok(Some(Self {
            zip,
            activity: files.iter().any(|file| {
                matches!(
                    file.shape,
                    Shape::Shares | Shape::Comments | Shape::Reactions
                )
            }),
            files,
            remaining: MAX_EXPANDED,
            limit: MAX_FILE,
            messages,
            left,
            several: folders.len() > 1,
        }))
    }

    /// Decode one known file whole, including its CRC, within its declared size.
    pub(super) fn bytes(&mut self, file: &Found) -> io::Result<Vec<u8>> {
        if file.size > self.limit.min(self.remaining) {
            return Err(invalid("export file exceeds the read limit"));
        }
        self.remaining -= file.size;
        let mut bytes = Vec::new();
        self.zip
            .by_index(file.index)?
            .take(file.size + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != file.size {
            return Err(invalid("export file length changed"));
        }
        Ok(bytes)
    }
}

fn has_header(zip: &mut ZipArchive<File>, index: usize, columns: &[&str]) -> io::Result<bool> {
    let mut start = Vec::new();
    // An entry this cannot decode is not proof of anything.
    let Ok(entry) = zip.by_index(index) else {
        return Ok(false);
    };
    if entry.take(HEADER_BYTES).read_to_end(&mut start).is_err() {
        return Ok(false);
    }
    Ok(Table::read(&start, columns, false).is_some())
}

/// Recognize an export, whichever of LinkedIn's two ZIPs it is.
pub fn claims_path(path: &Path) -> bool {
    let mut magic = [0u8; 4];
    open_regular_file(path)
        .and_then(|mut file| file.read_exact(&mut magic))
        .is_ok()
        && &magic == b"PK\x03\x04"
        && matches!(Export::open(path), Ok(Some(_)))
}
