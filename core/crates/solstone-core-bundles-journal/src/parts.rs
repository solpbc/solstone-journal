// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which files of a bundle are exports that the journal can import. The
//! importers are asked, each file the way an upload of it would be.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use serde::{Deserialize, Serialize};
use solstone_core_bundles::{Content, Entry, Rest, Sought, Taken, What, WorkError, Workspace};
use solstone_core_import_web::kept_file::{EXPORT_ENDINGS, recognized_upload};

use crate::bring::name;
use crate::{Bundles, Done};

/// Files with one ending that are asked about.
const MOST: usize = 1_000;
/// Files that weren't, and are still named.
const NAMED: usize = 100;
/// The importers read a whole JSON file into memory to say what it is.
const BIG: u64 = 64 << 20;
/// How many of the endings are archives. Those are asked about first, from the
/// outside in.
const ARCHIVES: usize = 2;
/// These take a zip by one name in it, so something else can be in there too.
const BY_A_NAME: [&str; 3] = ["ics", "strava", "apple_health"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parts {
    /// The version of the journal that worked it out.
    by: String,
    /// Some couldn't be asked about, and next time that can be different.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    ask_again: bool,
    /// Some couldn't be read without a password that's gone.
    #[serde(skip)]
    lacks_password: bool,
    pub parts: Vec<Part>,
    pub not_asked: NotAsked,
}

/// A file that one of the importers takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub file: u64,
    pub path: String,
    /// What it's in, outermost first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub around: Vec<String>,
    pub size: u64,
    pub importer: String,
    pub sha256: String,
    /// It's in a zip with a password.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub behind_password: bool,
}

/// Files that end like an export and that nobody was asked about.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotAsked {
    pub count: u64,
    /// Not all of them.
    pub first: Vec<Skipped>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skipped {
    pub file: u64,
    pub path: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub around: Vec<String>,
    pub size: u64,
    pub why: Why,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub behind_password: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    TooMany,
    TooBig,
    /// The journal's disk is too full to take it out.
    NoRoom,
    /// It isn't what was listed any more, or can't be read.
    FileChanged,
    /// Whoever was asked about it took everything with them, twice.
    KeptFailing,
    /// It's in a zip with a password, and that wasn't saved.
    NeedsPassword,
}

impl Parts {
    fn is_current(&self) -> bool {
        self.by == env!("CARGO_PKG_VERSION") && !self.ask_again
    }
}

impl Bundles<'_> {
    /// What was found out before, with every drive away. It's asked again when
    /// that was an older version of the journal, or when there was too little
    /// room or a file had changed, if the files can be reached.
    pub fn parts(&self, bundle: &str) -> Done<Parts> {
        let kept: Option<Parts> = self.workspace.kept_parts(bundle)?;
        let kept = match kept {
            Some(kept) if kept.is_current() => {
                return Ok(kept);
            }
            kept => kept,
        };
        let was_saved = self.workspace.is_finished(bundle);
        match (self.ask(bundle), kept) {
            // Less could be asked about than the last time.
            (Ok(parts), Some(kept)) if parts.ask_again && parts.parts.len() < kept.parts.len() => {
                Ok(kept)
            }
            // Nobody can read those again, and what was found out is still so.
            (Ok(parts), Some(kept)) if parts.lacks_password => {
                let kept = Parts {
                    by: parts.by,
                    ask_again: false,
                    ..kept
                };
                self.workspace.keep_parts(bundle, was_saved, &kept)?;
                Ok(kept)
            }
            (Ok(parts), _) => {
                self.workspace.keep_parts(bundle, was_saved, &parts)?;
                Ok(parts)
            }
            (Err(error), kept) => kept.ok_or(error),
        }
    }

    /// The bundles that [`Bundles::parts`] would have to ask about, listed or
    /// saved.
    pub(crate) fn unsorted(&self) -> Done<Vec<String>> {
        let listed = self.workspace.list()?.into_iter();
        let listed = listed.filter(|bundle| bundle.rest == Rest::Listed);
        let mut all: Vec<_> = listed.map(|bundle| bundle.id).collect();
        let saved = self.workspace.saved_bundles()?.saved.into_iter();
        all.extend(saved.map(|saved| saved.id));
        all.retain(|bundle| {
            let kept: Option<Parts> = self.workspace.kept_parts(bundle).ok().flatten();
            !kept.is_some_and(|kept| kept.is_current())
        });
        Ok(all)
    }

    fn ask(&self, bundle: &str) -> Done<Parts> {
        let mut survey = Survey::default();
        self.workspace
            .each(bundle, &mut |content| survey.see(content))?;
        let (mut archives, singles): (Vec<_>, Vec<_>) = std::mem::take(&mut survey.candidates)
            .into_iter()
            .partition(|candidate| candidate.ending < ARCHIVES);
        let mut asking = Asking {
            bundles: self,
            bundle,
            survey,
            taken: self.workspace.taken()?,
            asked: [0; EXPORT_ENDINGS.len()],
            taken_for: HashMap::new(),
            known: HashMap::new(),
            parts: Vec::new(),
            skipped: Vec::new(),
            count: 0,
            ask_again: false,
            lacks_password: false,
        };
        // Nothing inside an export is asked about.
        while !archives.is_empty() {
            let of = |candidate: &Candidate| asking.survey.depth(candidate);
            let least = archives.iter().map(of).min().unwrap_or(0);
            let (next, rest) = archives
                .into_iter()
                .partition(|candidate| asking.survey.depth(candidate) == least);
            asking.about(next)?;
            archives = rest;
        }
        asking.about(singles)?;
        asking.done()
    }
}

struct Candidate {
    id: u64,
    inside: Option<u64>,
    /// Its place among the endings.
    ending: usize,
}

/// What has to be known of a list before anyone's asked.
#[derive(Default)]
struct Survey {
    candidates: Vec<Candidate>,
    /// Each container, and the one that's in.
    containers: HashMap<u64, Option<u64>>,
    /// Those with a JSON file in them that's too big to read.
    big: HashSet<u64>,
}

impl Survey {
    fn see(&mut self, content: &Content) {
        let entry = &content.entry;
        if entry.what != What::File || entry.sha256.is_none() || content.not_saved {
            return;
        }
        if entry.format.is_some() {
            self.containers.insert(entry.id, entry.parent);
        }
        let Some((stem, ending)) = name(&entry.path).rsplit_once('.') else {
            return;
        };
        let is = |known: &&str| known.eq_ignore_ascii_case(ending);
        // `._photos.zip` is what a Mac leaves beside `photos.zip`.
        let Some(ending) = EXPORT_ENDINGS.iter().position(is) else {
            return;
        };
        if stem.is_empty() || stem.starts_with("._") {
            return;
        }
        let size = entry.size.unwrap_or(0);
        if EXPORT_ENDINGS[ending] == "json" && size > BIG {
            self.big.insert(entry.id);
            self.big.extend(entry.parent);
        }
        self.candidates.push(Candidate {
            id: entry.id,
            inside: entry.parent,
            ending,
        });
    }

    /// What it's in, from the inside out.
    fn around(&self, candidate: &Candidate) -> impl Iterator<Item = u64> {
        let out = |id: &u64| self.containers.get(id).copied().flatten();
        std::iter::successors(candidate.inside, out)
    }

    fn depth(&self, candidate: &Candidate) -> usize {
        self.around(candidate).count()
    }
}

/// The importer that knows it, if one does, or why nobody was asked.
type Answer = Result<Option<&'static str>, Why>;

struct Asking<'b> {
    bundles: &'b Bundles<'b>,
    bundle: &'b str,
    survey: Survey,
    taken: Taken<'b>,
    asked: [usize; EXPORT_ENDINGS.len()],
    /// The archives that are an export.
    taken_for: HashMap<u64, &'static str>,
    /// What was said about the same bytes before, under any name. That one of
    /// them couldn't be read isn't here.
    known: HashMap<String, Answer>,
    parts: Vec<Part>,
    skipped: Vec<(u64, Why)>,
    count: u64,
    ask_again: bool,
    lacks_password: bool,
}

impl Asking<'_> {
    fn skip(&mut self, id: u64, why: Why) {
        self.count += 1;
        self.ask_again |= matches!(why, Why::NoRoom | Why::FileChanged);
        self.lacks_password |= why == Why::NeedsPassword;
        if self.skipped.len() < NAMED {
            self.skipped.push((id, why));
        }
    }

    /// Whether it's in something that's an export as a whole.
    fn is_part_of_one(&self, candidate: &Candidate) -> bool {
        let mut around = self.survey.around(candidate);
        around.any(|id| {
            let is = self.taken_for.get(&id);
            is.is_some_and(|importer| !BY_A_NAME.contains(importer))
        })
    }

    /// Asks about all of these, as far as that goes.
    fn about(&mut self, candidates: Vec<Candidate>) -> Done<()> {
        let mut ask = HashMap::new();
        for candidate in candidates {
            if self.is_part_of_one(&candidate) {
                continue;
            }
            if self.survey.big.contains(&candidate.id) {
                self.skip(candidate.id, Why::TooBig);
            } else if self.asked[candidate.ending] == MOST {
                self.skip(candidate.id, Why::TooMany);
            } else {
                self.asked[candidate.ending] += 1;
                ask.insert(candidate.id, candidate);
            }
        }
        if ask.is_empty() {
            return Ok(());
        }
        let ids = ask.keys().copied().collect();
        let workspace = self.bundles.workspace;
        let mut found: Vec<_> = workspace.seek(self.bundle, &ids)?.into_iter().collect();
        found.sort_by_key(|(id, _)| *id);
        let (in_place, elsewhere): (Vec<_>, Vec<_>) = found
            .into_iter()
            .map(|(_, sought)| sought)
            .partition(|sought| sought.in_place().is_some());
        for sought in in_place {
            let (Some(path), Some(entry)) = (sought.in_place(), sought.file()) else {
                continue;
            };
            match workspace.is_in_place(&sought) {
                Ok(()) => {
                    let answer = self.look(path, entry);
                    self.answer(&sought, &ask, answer);
                }
                Err(WorkError::FileChanged) => self.skip(entry.id, Why::FileChanged),
                Err(error) => return Err(error.into()),
            }
        }
        // When one can't be read, the next one like it gets its turn.
        let unread = self.take(elsewhere, &ask)?;
        let unread = self.take(unread, &ask)?;
        for sought in &unread {
            let Some(entry) = sought.file() else { continue };
            self.skip(entry.id, Why::FileChanged);
        }
        Ok(())
    }

    /// Takes these out and asks about them, and nothing twice that's the same.
    /// What's left are the ones like those that couldn't be read.
    fn take(&mut self, all: Vec<Sought>, ask: &HashMap<u64, Candidate>) -> Done<Vec<Sought>> {
        let workspace = self.bundles.workspace;
        let is = |sought: &Sought| sought.file().and_then(|entry| entry.sha256.clone());
        let mut first = HashSet::new();
        let (take, again): (Vec<_>, Vec<_>) = all.into_iter().partition(|sought| {
            let is = is(sought).unwrap_or_default();
            !self.known.contains_key(&is) && first.insert(is)
        });
        if take.is_empty() && again.is_empty() {
            return Ok(Vec::new());
        }
        let mut answers = HashMap::new();
        let mut trouble: Option<WorkError> = None;
        let folder = &self.taken;
        let of = |entry: &Entry| {
            let ending = ask.get(&entry.id).map_or(0, |candidate| candidate.ending);
            format!("part.{}", EXPORT_ENDINGS[ending])
        };
        let open = &mut |entry: &Entry| Ok(folder.file(&of(entry))?.1);
        let done = &mut |entry: &Entry, file: Result<File, WorkError>| {
            let answer = match file {
                Ok(file) => {
                    drop(file);
                    let path = folder.path(&of(entry));
                    let answer = look(workspace, &path, entry);
                    // The next one with this ending makes it empty anyway.
                    let _ = fs::remove_file(path);
                    answer
                }
                Err(WorkError::NoRoom(_)) => Err(Why::NoRoom),
                Err(WorkError::NeedsPassword) => Err(Why::NeedsPassword),
                Err(WorkError::FileChanged | WorkError::Damaged) => Err(Why::FileChanged),
                Err(error) => {
                    trouble.get_or_insert(error);
                    return;
                }
            };
            answers.insert(entry.id, answer);
        };
        workspace.take_all(self.bundle, take.iter().cloned(), open, done)?;
        if let Some(error) = trouble {
            return Err(error.into());
        }
        let mut too_big = HashSet::new();
        for sought in &take {
            let Some(entry) = sought.file() else { continue };
            if let Some(answer) = answers.remove(&entry.id) {
                let is = is(sought).unwrap_or_default();
                match answer {
                    // That's about this one copy of it.
                    Err(Why::FileChanged) => {}
                    Err(Why::NoRoom) => {
                        too_big.insert(is);
                    }
                    answer => {
                        self.known.insert(is, answer);
                    }
                }
                self.answer(sought, ask, answer);
            }
        }
        let mut unread = Vec::new();
        for sought in again {
            let Some(entry) = sought.file() else { continue };
            let is = is(&sought).unwrap_or_default();
            match self.known.get(&is).copied() {
                // It's offered once.
                Some(Ok(Some(importer))) => {
                    self.taken_for.insert(entry.id, importer);
                }
                Some(Ok(None)) => {}
                Some(Err(why)) => self.skip(entry.id, why),
                None if too_big.contains(&is) => self.skip(entry.id, Why::NoRoom),
                None => unread.push(sought),
            }
        }
        Ok(unread)
    }

    fn look(&mut self, path: &Path, entry: &Entry) -> Answer {
        let is = entry.sha256.clone().unwrap_or_default();
        *self
            .known
            .entry(is)
            .or_insert_with(|| look(self.bundles.workspace, path, entry))
    }

    fn answer(&mut self, sought: &Sought, asked: &HashMap<u64, Candidate>, answer: Answer) {
        let Some(entry) = sought.file() else { return };
        let importer = match answer {
            Ok(Some(importer)) => importer,
            Ok(None) => return,
            Err(why) => return self.skip(entry.id, why),
        };
        self.taken_for.insert(entry.id, importer);
        let around = asked.get(&entry.id).map(|one| self.survey.around(one));
        let is_in_the_same = around
            .into_iter()
            .flatten()
            .any(|id| self.taken_for.get(&id) == Some(&importer));
        let sha256 = entry.sha256.clone().unwrap_or_default();
        let is_twice = self.parts.iter().any(|part| part.sha256 == sha256);
        if is_in_the_same || is_twice {
            return;
        }
        self.parts.push(Part {
            file: entry.id,
            path: entry.path.clone(),
            around: around_of(sought),
            size: entry.size.unwrap_or(0),
            importer: importer.to_owned(),
            sha256,
            behind_password: entry.behind_password,
        });
    }

    fn done(mut self) -> Done<Parts> {
        self.parts.sort_by_key(|part| part.file);
        let ids = self.skipped.iter().map(|(id, _)| *id).collect();
        let found = match self.skipped.is_empty() {
            true => HashMap::new(),
            false => self.bundles.workspace.seek(self.bundle, &ids)?,
        };
        let skipped = |(id, why): &(u64, Why)| {
            let sought = found.get(id)?;
            let entry = sought.file()?;
            Some(Skipped {
                file: *id,
                path: entry.path.clone(),
                around: around_of(sought),
                size: entry.size.unwrap_or(0),
                why: *why,
                behind_password: entry.behind_password,
            })
        };
        Ok(Parts {
            by: env!("CARGO_PKG_VERSION").to_owned(),
            ask_again: self.ask_again,
            lacks_password: self.lacks_password,
            not_asked: NotAsked {
                count: self.count,
                first: self.skipped.iter().filter_map(skipped).collect(),
            },
            parts: self.parts,
        })
    }
}

fn around_of(sought: &Sought) -> Vec<String> {
    sought.around().into_iter().map(str::to_owned).collect()
}

/// An importer that gives up on something odd hasn't recognized it. Neither has
/// one that took the whole process with it, and then it isn't asked forever.
fn look(workspace: &Workspace<'_>, path: &Path, entry: &Entry) -> Answer {
    let is = entry.sha256.as_deref().unwrap_or_default();
    if !workspace.asks_about(is).unwrap_or(true) {
        return Err(Why::KeptFailing);
    }
    let name = name(&entry.path);
    let importer = catch_unwind(AssertUnwindSafe(|| recognized_upload(path, name)));
    let _ = workspace.was_answered();
    Ok(importer.ok().flatten())
}
