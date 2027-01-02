// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reading what the journal keeps of its saved bundles, for finding things in
//! them. No drive is needed for that, and nothing here changes anything.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::batch::{About, Batch, Print};
use crate::entry::Entry;
use crate::insides::{Found, LONGEST_PREVIEW};
use crate::meter::hex;
use crate::place::VERSION;
use crate::workspace::{is_id, isnt_there, read_json};

/// A line of a saved bundle's list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Content {
    #[serde(flatten)]
    pub entry: Entry,
    /// The owner went on without it, so no place has it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_saved: bool,
}

/// A batch of a saved bundle. Nothing in it ever changes.
#[derive(Debug, Clone)]
pub struct Part {
    pub bundle: String,
    pub number: u32,
    /// When its bundle was added.
    pub added: String,
    folder: PathBuf,
    contents: Print,
    insides: Print,
    previews: Print,
}

/// A file's number, and where its line starts.
pub type Place = (u64, u64);

/// Where the lines of a batch are.
#[derive(Debug, Default)]
pub struct Places {
    pub contents: Vec<Place>,
    pub found: Vec<Place>,
}

/// Every batch there is, in the order the bundles were added.
#[derive(Debug, Default)]
pub struct Parts {
    pub parts: Vec<Part>,
    /// Bundles whose record in the journal is damaged.
    pub no_record: Vec<String>,
}

/// Whether the journal doesn't have a bundle any more. That its folder can't be
/// read says nothing.
pub fn is_gone(journal: &Path, bundle: &str) -> bool {
    isnt_there(&journal.join("bundles").join(bundle))
}

impl Parts {
    pub fn of(journal: &Path) -> io::Result<Self> {
        let mut all = Self::default();
        let mut bundles = Vec::new();
        let folder = journal.join("bundles");
        for id in names(&folder)?.into_iter().filter(|name| is_id(name)) {
            let folder = folder.join(&id);
            let numbers = names(&folder.join("batches"))?;
            let mut numbers: Vec<u32> = numbers.iter().filter_map(|n| n.parse().ok()).collect();
            numbers.sort_unstable();
            let about: Option<About> = read_json(&folder.join("bundle.json"));
            let part = |number: u32| {
                let folder = folder.join("batches").join(number.to_string());
                let batch: Batch = read_json(&folder.join("batch.json"))?;
                (batch.version == VERSION).then_some(Part {
                    bundle: id.clone(),
                    number,
                    added: about.as_ref()?.added.clone(),
                    folder,
                    contents: batch.contents,
                    insides: batch.insides,
                    previews: batch.previews,
                })
            };
            let parts: Vec<_> = numbers.iter().copied().filter_map(part).collect();
            // One that went to the Trash in the meantime isn't damaged.
            if parts.len() < numbers.len().max(1) && !isnt_there(&folder) {
                all.no_record.push(id.clone());
            }
            bundles.push(parts);
        }
        all.parts = bundles.into_iter().flatten().collect();
        let place = |part: &Part| (part.added.clone(), part.bundle.clone(), part.number);
        all.parts.sort_by_cached_key(place);
        all.no_record.sort_unstable();
        Ok(all)
    }

    /// How many bundles aren't saved yet, so that nothing here has them.
    pub fn waiting(journal: &Path) -> io::Result<usize> {
        let names = names(&journal.join("bundles/.workspace"))?;
        Ok(names.iter().filter(|name| is_id(name)).count())
    }
}

impl Part {
    /// Another batch never has the same. It says nothing about what's on the
    /// disk by now.
    pub fn is(&self) -> String {
        format!("{} {}", self.contents.sha256, self.insides.sha256)
    }

    /// Whether the journal still has it, as far as anyone can tell.
    pub fn is_there(&self) -> bool {
        !isnt_there(&self.folder)
    }

    /// How long its list and what was found are.
    pub fn length(&self) -> u64 {
        self.contents.length + self.insides.length
    }

    /// The two files as they are, for telling whether they changed since they
    /// couldn't be read. None when they're too short or too long already.
    pub fn looks(&self) -> Option<String> {
        let mut looks = String::new();
        for (file, print) in [("contents", &self.contents), ("insides", &self.insides)] {
            let metadata = fs::metadata(self.folder.join(file)).ok()?;
            if metadata.len() != print.length {
                return None;
            }
            let when = metadata.modified().ok()?;
            let when = when.duration_since(std::time::UNIX_EPOCH).ok()?;
            looks = format!("{looks}{file} {} {}\n", metadata.len(), when.as_nanos());
        }
        Some(looks)
    }

    /// Where the line of each file is, in the order of their numbers. All of
    /// both files is compared with their fingerprints. It ends with
    /// `Interrupted` when it's stopped.
    pub fn places(&self, stop: &AtomicBool) -> io::Result<Places> {
        Ok(Places {
            contents: self.places_in("contents", &self.contents, stop)?,
            found: self.places_in("insides", &self.insides, stop)?,
        })
    }

    fn places_in(&self, file: &str, print: &Print, stop: &AtomicBool) -> io::Result<Vec<Place>> {
        #[derive(Deserialize)]
        struct Id {
            id: u64,
        }
        let file = File::open(self.folder.join(file))?;
        let mut file = BufReader::with_capacity(1 << 20, file.take(print.length));
        let (mut said, mut line, mut at) = (Sha256::new(), Vec::new(), 0);
        let mut places = Vec::new();
        while at < print.length {
            if places.len().is_multiple_of(256) && stop.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            line.clear();
            let read = file.read_until(b'\n', &mut line)?;
            said.update(&line);
            let whole = line.strip_suffix(b"\n").ok_or(io::ErrorKind::InvalidData)?;
            places.push((serde_json::from_slice::<Id>(whole)?.id, at));
            at += read as u64;
        }
        if hex(&said.finalize()) != print.sha256 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // A container's line comes after the ones of what's in it.
        places.sort_unstable();
        Ok(places)
    }

    pub fn contents(&self) -> io::Result<Lines<Content>> {
        Lines::open(&self.folder.join("contents"))
    }

    pub fn found(&self) -> io::Result<Lines<Found>> {
        Lines::open(&self.folder.join("insides"))
    }

    /// A preview, by what was found.
    pub fn preview(&self, found: &Found) -> io::Result<Option<Vec<u8>>> {
        let Some((at, length)) = found.preview else {
            return Ok(None);
        };
        let end = at.checked_add(length);
        if length > LONGEST_PREVIEW || end.is_none_or(|end| end > self.previews.length) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut file = File::open(self.folder.join("previews"))?;
        file.seek(SeekFrom::Start(at))?;
        let mut preview = Vec::new();
        file.take(length).read_to_end(&mut preview)?;
        match preview.len() as u64 == length {
            true => Ok(Some(preview)),
            false => Err(io::ErrorKind::UnexpectedEof.into()),
        }
    }
}

/// Single lines of a file, by where they are.
pub struct Lines<T> {
    file: BufReader<File>,
    at: u64,
    line: Vec<u8>,
    is: std::marker::PhantomData<T>,
}

impl<T: DeserializeOwned> Lines<T> {
    fn open(path: &Path) -> io::Result<Self> {
        Ok(Self {
            file: BufReader::with_capacity(1 << 16, File::open(path)?),
            at: 0,
            line: Vec::new(),
            is: std::marker::PhantomData,
        })
    }

    /// The one after the last one that was asked for.
    pub(crate) fn following(&mut self) -> io::Result<Option<T>> {
        if self.file.fill_buf()?.is_empty() {
            return Ok(None);
        }
        self.at(self.at).map(Some)
    }

    /// It's quick when the lines are asked for in about their order.
    pub fn at(&mut self, at: u64) -> io::Result<T> {
        let skip = i64::try_from(at).map_err(|_| io::ErrorKind::InvalidInput)?
            - i64::try_from(self.at).map_err(|_| io::ErrorKind::InvalidInput)?;
        self.file.seek_relative(skip)?;
        self.line.clear();
        self.at = at + self.file.read_until(b'\n', &mut self.line)? as u64;
        Ok(serde_json::from_slice(&self.line)?)
    }
}

fn names(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let name = |entry: io::Result<fs::DirEntry>| Ok(entry?.file_name().into_string().ok());
    entries
        .filter_map(|entry| name(entry).transpose())
        .collect()
}
