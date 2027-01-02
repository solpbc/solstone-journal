// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reads everything a place has, to know that it's still there.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{self, BufRead, BufReader};
use std::sync::atomic::Ordering;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::batch::FIRST;
use crate::place::{Checks, Drive, Hold, Place, Trouble};
use crate::saved::Piece;
use crate::workspace::{Done, WorkError, Workspace};

/// How far a check got.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Progress {
    /// Batches that were read to the end, by bundle.
    #[serde(default)]
    read: BTreeMap<String, BTreeSet<u32>>,
    /// The one it's at, how many of its pieces were read, and since when.
    bundle: String,
    batch: u32,
    pieces: usize,
    since: String,
    /// By bundle, then batch.
    bad: BTreeMap<String, BTreeMap<u32, Vec<String>>>,
    /// Bundles whose key is nowhere any more.
    no_key: BTreeSet<String>,
    /// Bundles whose record in the journal is damaged.
    no_record: BTreeSet<String>,
}

impl Progress {
    /// How many pieces of a batch this check has read.
    pub(crate) fn pieces_read(&self, bundle: &str, number: u32) -> usize {
        let read = self.read.get(bundle);
        if read.is_some_and(|read| read.contains(&number)) {
            usize::MAX
        } else if (bundle, number) == (&self.bundle, self.batch) {
            self.pieces
        } else {
            0
        }
    }

    pub(crate) fn far(&self) -> (&str, u32, usize, usize) {
        let read = self.read.values().map(BTreeSet::len).sum();
        (&self.bundle, self.batch, self.pieces, read)
    }
}

/// What a check found.
#[derive(Debug, Clone, Serialize)]
pub struct Checked {
    pub place: String,
    /// It got to the end. If not, the next one carries on from here.
    pub done: bool,
    /// How many batches were read, and by bundle, the pieces that are missing
    /// or damaged.
    pub batches: usize,
    pub bad: BTreeMap<String, Vec<String>>,
    /// Bundles that nothing opens any more.
    pub no_key: Vec<String>,
    /// Bundles whose record in the journal is damaged, so that nobody can say
    /// what should be there. Their pieces count as unknown.
    pub no_record: Vec<String>,
    /// Pieces that nobody knows. They're left alone.
    pub unknown: usize,
}

impl Progress {
    /// Forgets the bundles that aren't there any more. One of them can come
    /// back, and then it's read again.
    fn forget_all_but(&mut self, there: &[(String, u32)]) {
        let is_there = |bundle: &String| there.iter().any(|(known, _)| known == bundle);
        self.read.retain(|bundle, _| is_there(bundle));
        self.bad.retain(|bundle, _| is_there(bundle));
        self.no_key.retain(is_there);
        self.no_record.retain(is_there);
        if !is_there(&self.bundle) {
            self.pieces = 0;
        }
    }
}

impl Workspace<'_> {
    /// Everything on a place is to be read again.
    pub fn want_check(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        let mut place = self.used_place(id)?;
        place.checks.wanted = true;
        // Whoever asks for it has the drive there, as far as they know.
        place.gone_at = None;
        self.save_place(&place)
    }

    /// The owner doesn't want that now. How far it got still counts.
    pub fn stop_check(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        self.no_check(id, None)
    }

    pub(crate) fn no_check(&self, id: &str, code: Option<String>) -> Done<()> {
        let mut place = self.place(id)?;
        place.checks = Checks {
            wanted: false,
            ended: Some(jiff::Timestamp::now().to_string()),
            code,
            ..place.checks
        };
        self.save_place(&place)
    }

    pub fn check_place(&self, id: &str) -> Done<Checked> {
        let _lease = self.lease()?;
        let mut place = self.used_place(id)?;
        // When it's cut off, it isn't over.
        place.checks.wanted = true;
        self.save_place(&place)?;
        let checked = self.check(place);
        match &checked {
            Ok(_) => {}
            Err(why) if why.is_away() => {
                self.couldnt_use(id, why)?;
            }
            Err(error) => self.no_check(id, Some(error.to_string()))?,
        }
        checked
    }

    fn check(&self, mut place: Place) -> Done<Checked> {
        let secret = self.secret()?;
        let mut drive = self.find(&mut place, &secret)?;
        self.opens_something(&drive, &secret)?;
        let keys = self.made_ready(&mut drive, &mut place, &secret, None)?;
        let mut batches = Vec::new();
        for (bundle, numbers) in &place.holds {
            let there = numbers.keys().filter(|_| self.is_finished(bundle));
            batches.extend(there.map(|number| (bundle.clone(), *number)));
        }
        let mut at = place.check.take().unwrap_or_else(|| Progress {
            read: BTreeMap::new(),
            bundle: String::new(),
            batch: 0,
            pieces: 0,
            since: String::new(),
            bad: BTreeMap::new(),
            no_key: BTreeSet::new(),
            no_record: BTreeSet::new(),
        });
        at.forget_all_but(&batches);
        // The one it was in the middle of comes first. Others can have come
        // back since, and that place would be lost.
        batches.sort_by_key(|(bundle, number)| (bundle, number) != (&at.bundle, &at.batch));
        let mut known = HashSet::new();
        let mut said = Instant::now();
        for (bundle, number) in &batches {
            let pieces = match self.pieces_of(bundle, *number) {
                Err(WorkError::Damaged) => {
                    at.no_record.insert(bundle.clone());
                    if let Some(hold) = hold_of(&mut place, bundle, *number) {
                        hold.isnt_known();
                        hold.stale = false;
                    }
                    continue;
                }
                pieces => pieces?,
            };
            let own = keys.of(bundle);
            let own: Vec<_> = own.iter().collect();
            if own.is_empty() {
                // Its pieces can be fine. Nothing here can tell.
                at.no_key.insert(bundle.clone());
                // With its key back, it's read from the start.
                at.read.remove(bundle);
                for piece in pieces {
                    known.insert(piece?.name);
                }
                if let Some(hold) = hold_of(&mut place, bundle, *number) {
                    hold.isnt_known();
                    hold.stale = false;
                }
                continue;
            }
            // An earlier run can have had none.
            at.no_key.remove(bundle);
            let was_read = at.read.get(bundle);
            let from = if was_read.is_some_and(|read| read.contains(number)) {
                usize::MAX
            } else if (bundle, number) == (&at.bundle, &at.batch) {
                at.pieces
            } else {
                0
            };
            if from == 0 {
                at.since = jiff::Timestamp::now().to_string();
                at.bad.retain(|of, bad| {
                    let _ = of == bundle && bad.remove(number).is_some();
                    !bad.is_empty()
                });
            }
            for (n, piece) in pieces.enumerate() {
                let piece = piece?;
                known.insert(piece.name.clone());
                if n < from {
                    continue;
                }
                let stop = || self.stop.load(Ordering::Relaxed);
                let good = drive.is_good(bundle, &piece, &own, None, &stop);
                if stop() || good.is_err() {
                    // Whatever was read so far still counts.
                    place.check = Some(at);
                    self.save_place(&place)?;
                    good?;
                    return Ok(self.checked(&place, false, batches.len(), 0));
                }
                if !good? {
                    let bad = at.bad.entry(bundle.clone()).or_default();
                    bad.entry(*number).or_default().push(piece.name);
                    if let Some(hold) = hold_of(&mut place, bundle, *number) {
                        hold.full = false;
                    }
                }
                (at.bundle, at.batch, at.pieces) = (bundle.clone(), *number, n + 1);
                if self.soon.load(Ordering::Relaxed) {
                    place.check = Some(at);
                    self.save_place(&place)?;
                    return Ok(self.checked(&place, false, batches.len(), 0));
                }
                if said.elapsed() >= self.every {
                    said = Instant::now();
                    place.check = Some(at.clone());
                    self.save_place(&place)?;
                }
            }
            // One that an earlier run finished keeps what was found then.
            if from == usize::MAX {
                continue;
            }
            at.read.entry(bundle.clone()).or_default().insert(*number);
            if let Some(hold) = hold_of(&mut place, bundle, *number) {
                let bad = at.bad.get(bundle).and_then(|bad| bad.get(number));
                hold.bad = bad.cloned().unwrap_or_default();
                hold.full = hold.bad.is_empty();
                hold.stale = false;
                hold.checked.clone_from(&at.since);
                place.check = Some(at.clone());
                self.save_place(&place)?;
            }
        }
        self.mend_passwords(&drive, &mut place, &secret)?;
        self.keep_names(&drive, &mut place, &secret);
        let there = drive
            .pieces()
            .map_err(|error| drive.why(Trouble::Drive(error)))?;
        let coming = self.coming_to(&place)?;
        // The Trash still has these, or they couldn't be removed yet.
        let removed = place.when_erased.values().chain(place.to_remove.values());
        known.extend(removed.flatten().cloned());
        let unknown = there
            .iter()
            .filter(|name| !known.contains(*name) && !coming.contains(*name));
        let unknown = unknown.count();
        place.check = None;
        place.checks = Checks {
            whole: Some(jiff::Timestamp::now().to_string()),
            no_key: at.no_key.iter().cloned().collect(),
            no_record: at.no_record.iter().cloned().collect(),
            unknown,
            ..Checks::default()
        };
        let mut result = place.clone();
        result.check = Some(at);
        self.save_place(&place)?;
        Ok(self.checked(&result, true, batches.len(), unknown))
    }

    fn checked(&self, place: &Place, done: bool, batches: usize, unknown: usize) -> Checked {
        let progress = place.check.as_ref();
        let bad = progress.map(|check| check.bad.clone()).unwrap_or_default();
        let names = |names: &BTreeSet<String>| names.iter().cloned().collect();
        let no_key = progress.map(|check| names(&check.no_key));
        let no_record = progress.map(|check| names(&check.no_record));
        Checked {
            place: place.id.clone(),
            done,
            batches,
            bad: bad
                .into_iter()
                .map(|(bundle, batches)| (bundle, batches.into_values().flatten().collect()))
                .collect(),
            no_key: no_key.unwrap_or_default(),
            no_record: no_record.unwrap_or_default(),
            unknown,
        }
    }

    /// Whether a place still has every piece by its name and length. It can be
    /// a copy that was cut off. Reading them is what a check is for.
    pub(crate) fn look_over(&self, drive: &Drive<'_>, place: &mut Place) -> Done<()> {
        let mut lacks = Vec::new();
        for (bundle, numbers) in &place.holds {
            let numbers = numbers.iter().filter(|(_, hold)| hold.full);
            for (number, _) in numbers.filter(|(number, _)| self.has_batch(bundle, **number)) {
                let mut bad = Vec::new();
                let pieces = match self.pieces_of(bundle, *number) {
                    // The journal's own record is hurt. That's for a check to
                    // say, and nothing new has to wait for it.
                    Err(WorkError::Damaged) => continue,
                    pieces => pieces?,
                };
                for piece in pieces {
                    let piece = piece?;
                    match drive.length(&piece.name) {
                        Ok(length) if length == piece.length => {}
                        Err(error) if !is_an_answer(&error) => {
                            return Err(drive.why(Trouble::Drive(error)));
                        }
                        _ => bad.push(piece.name),
                    }
                }
                if !bad.is_empty() {
                    lacks.push((bundle.clone(), *number, bad));
                }
            }
        }
        if lacks.is_empty() {
            return Ok(());
        }
        if !drive.still_there() {
            return Err(WorkError::PlaceGone);
        }
        for (bundle, number, bad) in lacks {
            if let Some(hold) = hold_of(place, &bundle, number) {
                (hold.full, hold.bad) = (false, bad);
            }
        }
        self.save_place(place)
    }

    /// Every piece of a batch, its list's own at the end.
    pub(crate) fn pieces_of(
        &self,
        bundle: &str,
        number: u32,
    ) -> Done<impl Iterator<Item = io::Result<Piece>>> {
        let lists = self.batch(bundle, number)?.lists;
        let file = BufReader::new(self.open_pieces(bundle, number)?);
        let pieces = file.lines().map(|line| Ok(serde_json::from_str(&line?)?));
        Ok(pieces.chain(lists.into_iter().map(Ok)))
    }

    /// What a drive has of a bundle, as it's sealed there. That counts pieces
    /// that nothing whole is in, too.
    pub fn sealed_bytes(&self, bundle: &str) -> Done<u64> {
        let mut all = 0_u64;
        for piece in self.pieces_of(bundle, FIRST)? {
            all = all.saturating_add(piece?.length);
        }
        Ok(all)
    }

    /// The pieces of bundles that are still on their way to this place.
    fn coming_to(&self, place: &Place) -> Done<HashSet<String>> {
        let mut names = HashSet::new();
        for bundle in self.list()? {
            if bundle.saving.is_some_and(|saving| saving.place == place.id) {
                let pieces = self.folder.join(&bundle.id).join("pieces");
                names.extend(crate::saved::names(&pieces)?);
            }
        }
        Ok(names)
    }
}

fn hold_of<'p>(place: &'p mut Place, bundle: &str, number: u32) -> Option<&'p mut Hold> {
    place.holds.get_mut(bundle)?.get_mut(&number)
}

/// The drive says there's no such piece. Any other error says nothing of it.
pub(crate) fn is_an_answer(error: &io::Error) -> bool {
    use io::ErrorKind::{InvalidInput, NotADirectory, NotFound};
    matches!(error.kind(), InvalidInput | NotADirectory | NotFound)
}
