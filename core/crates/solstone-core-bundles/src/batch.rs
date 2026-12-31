// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `bundles/<id>/`: a bundle that's been saved, and how it gets there.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::atomic::sync_file;

use crate::disk::{self, Step};
use crate::entry::{Entry, Problem, What};
use crate::meter::{hex, sha256};
use crate::piece::{Member, Type};
use crate::place::{Hold, VERSION};
use crate::save::{Halt, Hashed, Names, Ran, Ready, Save};
use crate::saved::{Held, Key, Piece, text};
use crate::seal::Secret;
use crate::workspace::{
    Counts, Done, Lines, WorkError, Workspace, create_private, is_folder, is_id, no_room,
    read_json, signed, write_private_json,
};

/// There's only one for now. Later ones add to a bundle and change nothing.
const FIRST: u32 = 1;

/// `bundle.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct About {
    version: u32,
    id: String,
    name: String,
    added: String,
    left_out_journal: bool,
    as_is: Vec<String>,
}

/// `batches/<number>/batch.json`. It never changes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Batch {
    version: u32,
    number: u32,
    saved: String,
    /// The source's own files that were saved.
    files: u64,
    bytes: u64,
    /// The ones that aren't what they were when they were listed.
    changed: u64,
    not_saved: u64,
    /// Everything in it, at every depth.
    counts: Counts,
    contents: Print,
    pieces: Print,
    /// The pieces that have this list.
    pub(crate) lists: Vec<Piece>,
}

/// What a file of the batch has to be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Print {
    length: u64,
    sha256: String,
}

/// A line of `contents`.
#[derive(Debug, Serialize, Deserialize)]
struct Content {
    #[serde(flatten)]
    entry: Entry,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    not_saved: bool,
}

/// A saved bundle, for showing.
#[derive(Debug, Clone, Serialize)]
pub struct Saved {
    pub id: String,
    pub name: String,
    pub added: String,
    pub saved: String,
    pub files: u64,
    pub bytes: u64,
    pub changed: u64,
    /// Files, links and folders that the owner went on without.
    pub not_saved: u64,
    pub left_out_journal: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub as_is: Vec<String>,
    pub counts: Counts,
    /// The places that have all of it, as far as anyone knows.
    pub places: Vec<String>,
}

/// Every bundle the journal has for good.
#[derive(Debug, Default, Serialize)]
pub struct SavedBundles {
    pub saved: Vec<Saved>,
    /// The ones whose record in the journal is damaged.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub no_record: Vec<String>,
}

impl Workspace<'_> {
    pub fn saved_bundles(&self) -> Done<SavedBundles> {
        let places = self.places_on_record()?;
        let mut bundles = SavedBundles::default();
        let folder = self.journal.join("bundles");
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(bundles),
            Err(error) => return Err(error.into()),
        };
        for entry in entries {
            let name = entry?.file_name();
            let Some(id) = name.to_str().filter(|id| is_id(id)) else {
                continue;
            };
            let about: Option<About> = read_json(&folder.join(id).join("bundle.json"));
            let (Some(about), Ok(batch)) = (about, self.batch(id, FIRST)) else {
                bundles.no_record.push(id.to_owned());
                continue;
            };
            let has_all = places.iter().filter(|place| {
                let batches = place.holds.get(id);
                batches.is_some_and(|batches| batches.get(&FIRST).is_some_and(|hold| hold.full))
            });
            bundles.saved.push(Saved {
                id: id.to_owned(),
                name: about.name,
                added: about.added,
                saved: batch.saved,
                files: batch.files,
                bytes: batch.bytes,
                changed: batch.changed,
                not_saved: batch.not_saved,
                left_out_journal: about.left_out_journal,
                as_is: about.as_is,
                counts: batch.counts,
                places: has_all.map(|place| place.id.clone()).collect(),
            });
        }
        let when = |a: &Saved, b: &Saved| (&a.added, &a.id).cmp(&(&b.added, &b.id));
        bundles.saved.sort_by(when);
        bundles.no_record.sort_unstable();
        Ok(bundles)
    }

    fn batch_folder(&self, bundle: &str, number: u32) -> PathBuf {
        let batches = self.journal.join("bundles").join(bundle).join("batches");
        batches.join(number.to_string())
    }

    pub(crate) fn batch(&self, bundle: &str, number: u32) -> Done<Batch> {
        let batch = self.batch_folder(bundle, number).join("batch.json");
        let batch: Batch = read_json(&batch).ok_or(WorkError::Damaged)?;
        match batch.version == VERSION {
            true => Ok(batch),
            false => Err(WorkError::Damaged),
        }
    }

    /// Whether the journal has this batch. A place's record can be ahead.
    pub(crate) fn has_batch(&self, bundle: &str, number: u32) -> bool {
        is_id(bundle) && is_folder(&self.batch_folder(bundle, number))
    }

    /// Where the pieces with its files are written down. A line that went
    /// missing there would be a piece that nobody looks for.
    pub(crate) fn open_pieces(&self, bundle: &str, number: u32) -> Done<File> {
        let file = self.batch_folder(bundle, number).join("pieces");
        let mut file = File::open(file).map_err(|_| WorkError::Damaged)?;
        let mut said = Hashed::new(io::sink());
        io::copy(&mut file, &mut said).map_err(|_| WorkError::Damaged)?;
        let (length, sha256) = (said.length, hex(&said.sha256.finalize()));
        if (Print { length, sha256 }) != self.batch(bundle, number)?.pieces {
            return Err(WorkError::Damaged);
        }
        file.rewind()?;
        Ok(file)
    }
}

/// Part of a list, small enough to go into a piece.
struct Cut {
    path: String,
    file: PathBuf,
    start: u64,
    size: u64,
}

impl Save<'_, '_> {
    /// Everything is on the drive. What's left is its list, and the move into
    /// the journal.
    pub(crate) fn finish(&mut self, secret: &Secret) -> Ran<()> {
        let (files, bytes) = self.state.files();
        // It's put together here, and moved in one step.
        let done = self.folder.join("done");
        if done.exists() {
            self.workspace.remove(&done)?;
        }
        let wanted = 4 * self.job.length + (64 << 20);
        let spare = self.workspace.room.spare()?;
        if spare < signed(wanted) {
            return Err(Halt::Rest(no_room(spare, wanted)));
        }
        let batch = done.join("batches").join(FIRST.to_string());
        create_private(&batch)?;
        let about = About {
            version: VERSION,
            id: self.id.clone(),
            name: self.job.name.clone(),
            added: self.job.added.clone(),
            left_out_journal: self.job.left_out_journal,
            as_is: self.job.as_is.clone(),
        };
        write_private_json(&done.join("bundle.json"), &about)?;
        let (contents, told) = self.write_contents(&batch.join("contents"))?;
        if told.saved != files {
            // Two in its list have one path, and only one of them is there.
            return Err(WorkError::Damaged.into());
        }
        let pieces = self.write_pieces(&batch.join("pieces"))?;
        let mut cuts = Vec::new();
        for (name, file) in [
            ("bundle.json", done.join("bundle.json")),
            ("contents", batch.join("contents")),
            ("pieces", batch.join("pieces")),
        ] {
            cuts.extend(self.cut(name, file)?);
        }
        self.stumbled = false;
        let lists = self.seal_list(&cuts)?;
        if self.stumbled {
            // Whatever that was can have hurt what was fine before.
            let mut good = self.look()?;
            for piece in &lists {
                good = good && self.is_good(piece, None)?;
            }
            if !good {
                return Err(WorkError::PlaceFailing.into());
            }
        }
        let batch_record = Batch {
            version: VERSION,
            number: FIRST,
            saved: jiff::Timestamp::now().to_string(),
            files,
            bytes,
            changed: told.changed,
            not_saved: told.not_saved,
            counts: told.counts,
            contents,
            pieces,
            lists,
        };
        write_private_json(&batch.join("batch.json"), &batch_record)?;
        for folder in [&batch, &done.join("batches"), &done] {
            disk::sync_folder(folder)?;
        }
        // Without its key, none of it would open.
        let keys = self
            .workspace
            .keep_keys(&self.drive, &mut self.place, secret, None);
        let keys = keys.map_err(|trouble| self.drive.why(trouble))?;
        if keys.of(&self.id).is_empty() || !self.drive.still_there() {
            return Err(WorkError::PlaceGone.into());
        }
        let now = jiff::Timestamp::now().to_string();
        let hold = Hold {
            full: true,
            checked: now,
            bad: Vec::new(),
        };
        let batches = self.place.holds.entry(self.id.clone()).or_default();
        batches.insert(FIRST, hold);
        self.workspace.save_place(&self.place)?;
        let disks = self.workspace.disks;
        disks.step(Step::Recorded, &done)?;
        let bundles = self.workspace.journal.join("bundles");
        fs::rename(&done, bundles.join(&self.id))?;
        disk::sync_folder(&bundles)?;
        disks.step(Step::Moved, &bundles)?;
        self.workspace.remove(&self.folder)?;
        Ok(())
    }

    /// The list as it is now that everything was read once more.
    fn write_contents(&self, path: &Path) -> Ran<(Print, Told)> {
        let mut now = HashMap::new();
        for piece in self.log.pieces(&self.state)? {
            for held in piece?.holds {
                if held.changed.is_some() {
                    now.insert(Key::of(&held.path()), held);
                }
            }
        }
        // What was in a file that changed or isn't there says nothing any more.
        let (mut stale, mut open) = (Vec::new(), None);
        let mut items = self.items()?;
        while let Some(item) = items.next()? {
            if let Some(from) = open.take() {
                stale.push(from..item.entry.id);
            }
            let there = self.state.there.get(&item.key);
            if !there.is_some_and(|at| at.is == item.listed) {
                open = Some(item.entry.id);
            }
        }
        stale.extend(open.map(|from| from..u64::MAX));
        let mut told = Told::default();
        let mut file = Printed::create(path)?;
        let mut lines = Lines::open(&self.folder.join("entries.jsonl"), 0)?;
        lines.end = self.job.length;
        let mut names = Names::new(&self.source);
        let is_stale = |id: u64| {
            let at = stale.partition_point(|range| range.end <= id);
            stale.get(at).is_some_and(|range| range.contains(&id))
        };
        while let Some(mut entry) = lines.next()? {
            if entry.same_as.is_some_and(is_stale) {
                // What's in it was only listed there, so nothing says it now.
                (entry.same_as, entry.problem, entry.cut) = (None, None, true);
            }
            let content = if entry.parent.is_some() {
                if is_stale(entry.id) {
                    continue;
                }
                Content {
                    entry,
                    not_saved: false,
                }
            } else {
                let item = names.item(entry);
                self.content(item.key, item.entry, item.listed, &now, &mut told)
            };
            told.counts.add(&content.entry);
            let mut line = serde_json::to_vec(&content).map_err(io::Error::from)?;
            line.push(b'\n');
            file.write_all(&line)?;
        }
        Ok((file.finish()?, told))
    }

    fn content(
        &self,
        key: Key,
        entry: Entry,
        listed: crate::saved::Print,
        now: &HashMap<Key, Held>,
        told: &mut Told,
    ) -> Content {
        let is_file = entry.what == What::File;
        let Some(at) = self.state.there.get(&key) else {
            told.not_saved += u64::from(self.state.not.contains_key(&key));
            let why = self.state.not.get(&key).copied();
            let problem = why.or(entry.problem);
            return Content {
                entry: Entry {
                    problem,
                    ..without_insides(entry)
                },
                not_saved: true,
            };
        };
        told.saved += u64::from(is_file);
        if !is_file || at.is == listed {
            return Content {
                entry,
                not_saved: false,
            };
        }
        told.changed += 1;
        let held = now.get(&key);
        let entry = Entry {
            size: Some(at.size),
            sha256: held.and_then(|held| held.whole().cloned()),
            modified: held.and_then(|held| held.changed.as_ref()?.modified.clone()),
            problem: Some(Problem::Changed),
            ..without_insides(entry)
        };
        Content {
            entry,
            not_saved: false,
        }
    }

    fn write_pieces(&self, path: &Path) -> Ran<Print> {
        let mut file = Printed::create(path)?;
        for piece in self.log.pieces(&self.state)? {
            let piece = piece?;
            if !piece.list {
                let mut line = serde_json::to_vec(&piece).map_err(io::Error::from)?;
                line.push(b'\n');
                file.write_all(&line)?;
            }
        }
        Ok(file.finish()?)
    }

    fn cut(&self, name: &str, file: PathBuf) -> io::Result<Vec<Cut>> {
        let most = self.workspace.sizes.alone.max(1);
        let length = fs::metadata(&file)?.len();
        let all = length.div_ceil(most).max(1);
        let cuts = (0..all).map(|n| Cut {
            path: match name {
                "bundle.json" => format!("list/{FIRST}/{name}"),
                _ => format!("list/{FIRST}/{name}-{:05}-of-{all:05}", n + 1),
            },
            file: file.clone(),
            start: n * most,
            size: most.min(length - n * most),
        });
        Ok(cuts.collect())
    }

    /// Seals the batch's list like everything else. When a run before this
    /// one did that already, it stays.
    fn seal_list(&mut self, cuts: &[Cut]) -> Ran<Vec<Piece>> {
        let mut wanted = Vec::new();
        for cut in cuts {
            wanted.push((cut.path.clone(), Some(hex(&sha256(&cut.read()?)))));
        }
        let there = self.lists()?;
        let holds = there.iter().flat_map(|piece| &piece.holds);
        let mut same = holds
            .map(|held| (held.path.clone(), held.sha256.clone()))
            .eq(wanted.iter().cloned());
        if same && self.all_again {
            for piece in &there {
                same &= self.is_good(piece, None)?;
            }
        }
        if !same {
            for piece in there {
                self.take_back(&piece.name)?;
            }
            self.state = self.log.state(&HashSet::new())?;
            let mut sealing = None;
            for (cut, (_, sha256)) in cuts.iter().zip(wanted) {
                let ready = cut.ready(sha256)?;
                sealing = match sealing {
                    Some(sealing) if !self.has_room(&sealing, &ready)? => {
                        self.put(sealing)?;
                        None
                    }
                    sealing => sealing,
                };
                let mut open = match sealing.take() {
                    Some(sealing) => sealing,
                    None => self.begin(true)?,
                };
                open.add(&self.id, ready)?;
                sealing = Some(open);
            }
            if let Some(sealing) = sealing {
                self.put(sealing)?;
            }
        }
        Ok(self.lists()?)
    }

    fn lists(&self) -> io::Result<Vec<Piece>> {
        let pieces = self.log.pieces(&self.state)?;
        pieces
            .filter(|piece| piece.as_ref().map_or(true, |piece| piece.list))
            .collect()
    }
}

impl Cut {
    fn read(&self) -> io::Result<Vec<u8>> {
        let mut file = File::open(&self.file)?;
        file.seek(SeekFrom::Start(self.start))?;
        let mut bytes = Vec::new();
        file.take(self.size).read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn ready(&self, sha256: Option<String>) -> io::Result<Ready> {
        let (path, raw_path) = text(self.path.as_bytes());
        Ok(Ready {
            member: Member {
                path: self.path.clone().into(),
                is: Type::File,
                size: self.size,
                mode: 0o600,
                modified: (0, 0),
                link: Vec::new(),
            },
            held: Held {
                path,
                raw_path,
                what: What::File,
                size: self.size,
                at: 0,
                sha256,
                changed: None,
                part: None,
            },
            contents: self.read()?,
        })
    }
}

/// What a finished list comes to.
#[derive(Default)]
struct Told {
    counts: Counts,
    saved: u64,
    changed: u64,
    not_saved: u64,
}

/// A container that isn't what was listed. What it holds isn't known.
fn without_insides(entry: Entry) -> Entry {
    Entry {
        format: None,
        opened: None,
        same_as: None,
        cut: false,
        ..entry
    }
}

/// Writes a file, and says what it has to be from then on.
pub(crate) struct Printed {
    file: BufWriter<File>,
    sha256: Sha256,
    length: u64,
}

impl Printed {
    pub(crate) fn create(path: &Path) -> io::Result<Self> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        Ok(Self {
            file: BufWriter::with_capacity(1 << 20, options.open(path)?),
            sha256: Sha256::new(),
            length: 0,
        })
    }

    pub(crate) fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.file.write_all(bytes)?;
        self.sha256.update(bytes);
        self.length += bytes.len() as u64;
        Ok(())
    }

    pub(crate) fn finish(self) -> io::Result<Print> {
        let file = self.file.into_inner().map_err(|error| error.into_error())?;
        sync_file(&file)?;
        Ok(Print {
            length: self.length,
            sha256: hex(&self.sha256.finalize()),
        })
    }
}
