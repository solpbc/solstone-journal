// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What's there twice. Two files are the same when their contents are,
//! whatever their names.
//!
//! The first one is in the bundle that was added first, and comes first in its
//! list. All others are copies. A container that's a copy counts once, and
//! nothing in it counts, neither as a copy nor as the first one.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::AddAssign;

use rusqlite::Connection;
use serde::Serialize;

use crate::SearchError;
use crate::find::{In, place};
use crate::index::{NotSearched, Ready, Search, Trouble, number, signed};

/// How many rows are read at a time.
const ROWS: i64 = 1 << 16;

/// How many files, and the space they take where they are.
#[derive(Debug, Clone, std::marker::Copy, Default, PartialEq, Eq, Serialize)]
pub struct Total {
    pub files: u64,
    pub bytes: u64,
    /// Some are in something that's packed as a whole. They take less there,
    /// and nobody can say how much.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub at_most: bool,
}

impl AddAssign<Space> for Total {
    fn add_assign(&mut self, space: Space) {
        self.files += 1;
        self.bytes += space.bytes;
        self.at_most |= space.at_most;
    }
}

#[derive(Debug, Clone, std::marker::Copy, PartialEq, Eq)]
struct Space {
    bytes: u64,
    at_most: bool,
}

/// What two bundles have in common, each thing once, with the space it takes
/// in the one that was added later.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Pair {
    pub first: String,
    pub later: String,
    #[serde(flatten)]
    pub total: Total,
}

/// The copies in every bundle that has any, and what they share.
#[derive(Debug, Serialize)]
pub struct Shared {
    pub bundles: Vec<InBundle>,
    /// The ones that share the most space come first.
    pub pairs: Vec<Pair>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_searched: Vec<NotSearched>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct InBundle {
    pub bundle: String,
    #[serde(flatten)]
    pub total: Total,
}

/// The copies in one bundle.
#[derive(Debug, Serialize)]
pub struct Copies {
    #[serde(flatten)]
    pub total: Total,
    /// In the order of its list.
    pub copies: Vec<Copy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_searched: Vec<NotSearched>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Copy {
    pub id: u64,
    pub path: Vec<String>,
    pub bytes: u64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub at_most: bool,
    /// The one that isn't a copy.
    pub first: In,
}

/// A row of a search file.
struct File {
    id: u64,
    parent: Option<u64>,
    space: Space,
    sha256: Option<[u8; 32]>,
}

fn rows(db: &Connection, after: i64) -> Result<Vec<File>, Trouble> {
    let mut find = db.prepare(
        "SELECT id, parent, space, at_most, sha256 FROM file WHERE id > ? ORDER BY id LIMIT ?",
    )?;
    let files = find.query_map([after, ROWS], |row| {
        let parent = row.get::<_, Option<i64>>(1)?.is_some();
        Ok(File {
            id: number(row, 0)?,
            parent: parent.then(|| number(row, 1)).transpose()?,
            space: Space {
                bytes: number(row, 2)?,
                at_most: row.get(3)?,
            },
            sha256: row.get(4)?,
        })
    })?;
    Ok(files.collect::<Result<_, _>>()?)
}

/// Where something is first, as the number of its batch and its own, and the
/// other bundles that have it.
struct Seen {
    part: usize,
    id: u64,
    later: Vec<u32>,
}

/// A copy, and where the first one is.
struct Found {
    part: usize,
    id: u64,
    space: Space,
    first: (usize, u64),
}

/// Goes through all files in the order that makes the first one the first.
#[derive(Default)]
struct Tally {
    seen: HashMap<[u8; 32], Seen>,
    /// The bundle of each batch, as a number.
    bundles: Vec<u32>,
    totals: BTreeMap<u32, Total>,
    pairs: HashMap<(u32, u32), Total>,
    /// Copies, and everything in them, in the batch it's at.
    out: HashSet<u64>,
}

impl Tally {
    /// Gives the copy, when it is one.
    fn add(&mut self, part: usize, file: &File) -> Option<Found> {
        if file.parent.is_some_and(|parent| self.out.contains(&parent)) {
            self.out.insert(file.id);
            return None;
        }
        let (id, space) = (file.id, file.space);
        let sha256 = file.sha256?;
        let Some(seen) = self.seen.get_mut(&sha256) else {
            let later = Vec::new();
            self.seen.insert(sha256, Seen { part, id, later });
            return None;
        };
        self.out.insert(id);
        let (first, bundle) = (self.bundles[seen.part], self.bundles[part]);
        *self.totals.entry(bundle).or_default() += space;
        if first != bundle && seen.later.last() != Some(&bundle) {
            for before in [first].iter().chain(&seen.later) {
                *self.pairs.entry((*before, bundle)).or_default() += space;
            }
            seen.later.push(bundle);
        }
        let first = (seen.part, seen.id);
        Some(Found {
            part,
            id,
            space,
            first,
        })
    }
}

impl Search<'_> {
    /// Goes through everything, or only up to one bundle. Then it gives that
    /// one's copies.
    fn tally(
        &self,
        ready: &mut Ready,
        only: Option<&str>,
    ) -> Result<(Tally, Vec<Found>), SearchError> {
        'again: loop {
            let (mut tally, mut copies) = (Tally::default(), Vec::new());
            let mut last = "";
            for (n, part) in ready.parts.iter().enumerate() {
                let is_new = !last.is_empty() && part.bundle != last;
                if is_new && only == Some(last) {
                    break;
                }
                last = &part.bundle;
                let number = tally
                    .bundles
                    .last()
                    .map_or(0, |last| last + u32::from(is_new));
                tally.bundles.push(number);
                tally.out.clear();
                let mut after = -1;
                loop {
                    self.go_on()?;
                    let rows = match self.with(part, &|_, db| rows(db, after))? {
                        Ok(rows) => rows,
                        Err(why) => {
                            // Without this one, others are the first.
                            ready.without(vec![(n, why)]);
                            continue 'again;
                        }
                    };
                    let Some(end) = rows.last() else {
                        break;
                    };
                    after = signed(end.id);
                    let found = rows.iter().filter_map(|file| tally.add(n, file));
                    if only == Some(last) {
                        copies.extend(found);
                    } else {
                        found.for_each(drop);
                    }
                }
            }
            return Ok((tally, copies));
        }
    }

    /// What every bundle has twice, and what each two of them share. Or only
    /// what one of them does, with the earlier ones and the later ones.
    pub fn shared(
        &self,
        only: Option<&str>,
        after: u64,
        limit: u64,
    ) -> Result<Shared, SearchError> {
        let mut ready = self.ready()?;
        let (tally, _) = self.tally(&mut ready, None)?;
        if let Some(only) = only {
            is_searched(&ready, only)?;
        }
        let of = tally.bundles.iter().zip(&ready.parts);
        let names: HashMap<u32, &String> = of.map(|(n, part)| (*n, &part.bundle)).collect();
        let name = |bundle: u32| names[&bundle].clone();
        let is_it = |bundle: &u32| only.is_none_or(|only| names[bundle] == only);
        let mut pairs: Vec<_> = tally.pairs.into_iter().collect();
        pairs.retain(|((first, later), _)| is_it(first) || is_it(later));
        pairs.sort_unstable_by_key(|(pair, total)| (Reverse(total.bytes), *pair));
        let (pairs, next) = page(pairs, after, limit);
        let pair = |((first, later), total)| Pair {
            first: name(first),
            later: name(later),
            total,
        };
        let in_bundle = |(bundle, total)| InBundle {
            bundle: name(bundle),
            total,
        };
        let totals = tally.totals.into_iter();
        let totals = totals.filter(|(bundle, _)| is_it(bundle));
        Ok(Shared {
            bundles: totals.map(in_bundle).collect(),
            pairs: pairs.into_iter().map(pair).collect(),
            next,
            not_searched: ready.not.clone(),
        })
    }

    /// What one bundle has that's there twice, in it or in an earlier one.
    pub fn copies(&self, bundle: &str, after: u64, limit: u64) -> Result<Copies, SearchError> {
        let mut ready = self.ready()?;
        loop {
            let (tally, copies) = self.tally(&mut ready, Some(bundle))?;
            is_searched(&ready, bundle)?;
            let mut total = Total::default();
            copies.iter().for_each(|copy| total += copy.space);
            drop(tally);
            let (copies, next) = page(copies, after, limit);
            let mut asked = HashMap::<usize, Vec<u64>>::new();
            for copy in &copies {
                asked.entry(copy.part).or_default().push(copy.id);
                asked.entry(copy.first.0).or_default().push(copy.first.1);
            }
            let numbers: Vec<_> = asked.keys().copied().collect();
            let parts: Vec<_> = numbers.iter().map(|n| ready.parts[*n].clone()).collect();
            let done = self.each(&parts, |n, part, db| {
                let ids = &asked[&numbers[n]];
                let mut contents = part.contents()?;
                let place = |id| Ok((id, place(part, db, &mut contents, id)?));
                ids.iter()
                    .copied()
                    .map(place)
                    .collect::<Result<Vec<_>, Trouble>>()
            })?;
            let (mut places, mut bad) = (HashMap::new(), Vec::new());
            for (n, done) in numbers.into_iter().zip(done) {
                match done {
                    Ok(done) => places.extend(done.into_iter().map(|(id, place)| ((n, id), place))),
                    Err(why) => bad.push((n, why)),
                }
            }
            if !bad.is_empty() {
                ready.without(bad);
                continue;
            }
            let copy = |copy: Found| Copy {
                id: copy.id,
                path: places[&(copy.part, copy.id)].path.clone(),
                bytes: copy.space.bytes,
                at_most: copy.space.at_most,
                first: places[&copy.first].clone(),
            };
            return Ok(Copies {
                total,
                copies: copies.into_iter().map(copy).collect(),
                next,
                not_searched: ready.not,
            });
        }
    }
}

/// Whether a bundle is one of those that were gone through.
fn is_searched(ready: &Ready, bundle: &str) -> Result<(), SearchError> {
    if ready.parts.iter().any(|part| part.bundle == bundle) {
        return Ok(());
    }
    let not = ready.not.iter().find(|not| not.bundle == bundle);
    Err(not.map_or(SearchError::NoSuchBundle, |not| {
        SearchError::NotSearched(not.why)
    }))
}

/// Some of these, and where to go on.
fn page<T>(all: Vec<T>, after: u64, limit: u64) -> (Vec<T>, Option<u64>) {
    let end = after.saturating_add(limit);
    let next = (all.len() as u64 > end).then_some(end);
    let number = |n| usize::try_from(n).unwrap_or(usize::MAX);
    let page = all.into_iter().skip(number(after)).take(number(limit));
    (page.collect(), next)
}
