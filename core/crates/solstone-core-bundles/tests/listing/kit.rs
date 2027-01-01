// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::Cell;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};
use solstone_core_bundles::{
    Checkpoint, Entry, Finished, Limits, ListError, Opened, Options, Password, Resume, Sink,
    Source, Summary, list,
};
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

pub(crate) const MIB: u64 = 1024 * 1024;

pub(crate) fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/listing/fixtures")
        .join(name)
}

pub(crate) fn read_fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixture(name)).unwrap()
}

pub(crate) fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

type Meanwhile = (&'static str, Box<dyn FnMut()>);

/// Keeps a list the way a caller has to: entries count once there's a
/// checkpoint after them.
#[derive(Default)]
pub(crate) struct Kept {
    pub(crate) entries: Vec<Entry>,
    pub(crate) checkpoint: Option<Checkpoint>,
    pub(crate) safe: usize,
    /// Every checkpoint so far, and how many entries came before it.
    pub(crate) checkpoints: Vec<(Checkpoint, usize)>,
    /// Stops the listing when this many calls have come in.
    pub(crate) stop_after: Option<usize>,
    pub(crate) calls: usize,
    pub(crate) stop: Arc<AtomicBool>,
    /// Something that happens elsewhere when an entry with this path comes in.
    pub(crate) meanwhile: Option<Meanwhile>,
}

impl Kept {
    fn called(&mut self) {
        self.calls += 1;
        if self.stop_after == Some(self.calls) {
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    /// What a caller goes on with after a stop.
    pub(crate) fn resume(&mut self, limits: &Limits) -> Option<Resume> {
        self.entries.truncate(self.safe);
        let checkpoint = self.checkpoint.clone()?;
        // Saved and read back, as a caller would.
        let saved = serde_json::to_string(&checkpoint).unwrap();
        let mut finished = Finished::new(limits);
        for entry in &self.entries {
            finished.add(entry);
        }
        Some(Resume {
            checkpoint: serde_json::from_str(&saved).unwrap(),
            finished,
        })
    }
}

impl Sink for Kept {
    fn entry(&mut self, entry: &Entry) -> io::Result<()> {
        self.entries.push(entry.clone());
        if let Some((path, act)) = &mut self.meanwhile
            && entry.path == *path
        {
            act();
        }
        self.called();
        Ok(())
    }

    fn checkpoint(&mut self, checkpoint: &Checkpoint) -> io::Result<()> {
        self.checkpoint = Some(checkpoint.clone());
        self.safe = self.entries.len();
        self.checkpoints.push((checkpoint.clone(), self.safe));
        self.called();
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct Listing {
    pub(crate) entries: Vec<Entry>,
    pub(crate) summary: Summary,
}

impl Listing {
    /// The one entry with this path.
    pub(crate) fn at(&self, path: &str) -> &Entry {
        let mut found = self.entries.iter().filter(|entry| entry.path == path);
        let entry = found
            .next()
            .unwrap_or_else(|| panic!("{path} isn't in {:#?}", self.entries));
        assert!(found.next().is_none(), "{path} is listed twice");
        entry
    }

    pub(crate) fn paths(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.path.as_str()).collect()
    }
}

pub(crate) fn limits() -> Limits {
    Limits::with_scratch(64 * MIB)
}

pub(crate) struct Run<'a> {
    pub(crate) limits: Limits,
    pub(crate) still_there: &'a dyn Fn() -> bool,
    pub(crate) resume: Option<Resume>,
    pub(crate) password: Option<&'a Password>,
}

impl Default for Run<'_> {
    fn default() -> Self {
        Self {
            limits: limits(),
            still_there: &|| true,
            resume: None,
            password: None,
        }
    }
}

impl Run<'_> {
    /// All of it in one go.
    pub(crate) fn listing(self, source: &Source) -> Listing {
        let mut kept = Kept::default();
        let summary = self.go(source, &mut kept).unwrap();
        assert_eq!(summary.entries, kept.entries.len() as u64);
        let problems = kept.entries.iter().filter(|e| e.problem.is_some()).count();
        assert_eq!(summary.problems, problems as u64);
        Listing {
            entries: kept.entries,
            summary,
        }
    }

    pub(crate) fn go(self, source: &Source, kept: &mut Kept) -> Result<Summary, ListError> {
        let scratch = tempfile::tempdir().unwrap();
        let options = Options {
            limits: self.limits,
            scratch: scratch.path().to_path_buf(),
            skip: Vec::new(),
            stop: Arc::clone(&kept.stop),
            still_there: self.still_there,
            resume: self.resume,
            password: self.password,
        };
        let done = list(source, options, kept);
        let left = std::fs::read_dir(scratch.path()).unwrap().count();
        // On Unix a scratch file never has a name, so this is for Windows. The
        // crate itself asserts that the space it counted is all given back.
        assert_eq!(left, 0, "scratch isn't empty");
        done
    }
}

pub(crate) fn list_with(source: &Source, limits: Limits) -> Listing {
    let run = Run {
        limits,
        ..Run::default()
    };
    run.listing(source)
}

pub(crate) fn list_files(files: &[PathBuf]) -> Listing {
    list_with(&Source::Files(files.to_vec()), limits())
}

/// A bundle of files made for one test, followed by one that has to be listed
/// whatever the others are.
pub(crate) struct Bundle {
    pub(crate) folder: tempfile::TempDir,
}

pub(crate) const SIBLING: &str = "zz-sibling.zip";

impl Bundle {
    pub(crate) fn new(files: &[(&str, &[u8])]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        for (name, contents) in files {
            let path = folder.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        }
        let sibling = zip_of(&[("sibling.txt", b"still here\n")]);
        std::fs::write(folder.path().join(SIBLING), sibling).unwrap();
        Self { folder }
    }

    pub(crate) fn source(&self) -> Source {
        Source::Folder(self.folder.path().to_path_buf())
    }

    pub(crate) fn list(&self, limits: Limits) -> Listing {
        let listing = list_with(&self.source(), limits);
        assert_sibling(&listing);
        listing
    }
}

pub(crate) fn assert_sibling(listing: &Listing) {
    let sibling = listing.entries.iter();
    let sibling = sibling.filter(|entry| entry.path == "sibling.txt").count();
    assert_eq!(sibling, 1, "the file after it wasn't listed");
    let zip = listing.at(SIBLING);
    assert_eq!((zip.opened, zip.problem), (Some(Opened::Opened), None));
}

pub(crate) fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    zip_with(files, CompressionMethod::Deflated)
}

pub(crate) fn stored_zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    zip_with(files, CompressionMethod::Stored)
}

fn zip_with(files: &[(&str, &[u8])], method: CompressionMethod) -> Vec<u8> {
    let mut zip = ZipWriter::new(io::Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(method);
    for (name, contents) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(contents).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

pub(crate) fn tar_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    for (name, contents) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        header.set_mode(0o644);
        header.set_mtime(1_562_243_696);
        tar.append_data(&mut header, name, *contents).unwrap();
    }
    tar.into_inner().unwrap()
}

/// One tar header, written field by field.
pub(crate) fn tar_header(kind: u8, name: &str, size: u64) -> Vec<u8> {
    let mut header = tar::Header::new_ustar();
    header.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
    header.set_entry_type(tar::EntryType::new(kind));
    header.set_size(size);
    header.set_cksum();
    header.as_bytes().to_vec()
}

pub(crate) fn padded(contents: &[u8]) -> Vec<u8> {
    let mut contents = contents.to_vec();
    contents.resize(contents.len().next_multiple_of(512), 0);
    contents
}

pub(crate) fn gzip(contents: &[u8]) -> Vec<u8> {
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(contents).unwrap();
    gz.finish().unwrap()
}

/// The same numbers on every run.
pub(crate) struct Dice(Cell<u64>);

impl Dice {
    pub(crate) fn new(seed: u64) -> Self {
        Self(Cell::new(seed))
    }

    pub(crate) fn below(&self, limit: usize) -> usize {
        let mut x = self.0.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0.set(x);
        usize::try_from(x % limit as u64).unwrap()
    }
}
