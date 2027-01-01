// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io;

use rusqlite::{Connection, OptionalExtension};
use serde::{Serialize, Serializer};
use serde_json::{Value, to_value};
use solstone_core_bundles::{Content, Found, Kind, Lines, Part, Parts, Problem, What, is_gone};

use crate::SearchError;
use crate::folders::{Around, Inner, Open, in_its_folder, open_of};
use crate::index::{NotSearched, Ready, Search, Trouble, number, signed, tags};
use crate::words::Wanted;

/// What's looked for. Everything in `words` is a word, and all of them have to
/// be there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query {
    /// None at all finds every file that has the rest.
    pub words: String,
    pub bundle: Option<String>,
    pub kind: Option<Kind>,
    /// Only the files that the owner went on without.
    pub not_saved: bool,
    /// How many to pass over.
    pub after: u64,
    pub limit: u64,
}

/// What has the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    /// The file's own name.
    Name,
    /// What's in it, or that and its name together.
    Text,
    /// Only together with the folders it's in.
    Folders,
}

#[derive(Debug, Serialize)]
pub struct Hits {
    /// Names come first, then text, then folders. Each of these goes from the
    /// bundle that was added first to the last one, in the order of its list.
    pub hits: Vec<Hit>,
    /// How many there are in each bundle that has any.
    pub bundles: Vec<Place>,
    /// Go on after this many.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<u64>,
    /// Bundles that aren't saved yet, so they weren't searched.
    pub waiting: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_searched: Vec<NotSearched>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Place {
    pub bundle: String,
    pub files: u64,
}

#[derive(Debug, Serialize)]
pub struct Hit {
    pub bundle: String,
    pub id: u64,
    /// Through every container it's in, from the outside in.
    pub path: Vec<String>,
    /// When there's something in it to go through.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<Open>,
    pub what: What,
    pub kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taken: Option<String>,
    /// Without it, a folder that couldn't be opened looks empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub not_saved: bool,
    pub preview: bool,
    pub by: By,
    /// Some of its text, around the words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
}

/// Everything about one file.
#[derive(Debug, Serialize)]
pub struct About {
    pub bundle: String,
    /// Through every container it's in, from the outside in.
    pub path: Vec<String>,
    /// The way to the folder it's in.
    #[serde(rename = "in")]
    pub around: Vec<Around>,
    /// The same as in that folder.
    #[serde(flatten, serialize_with = "without_path")]
    pub inner: Inner,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<Found>,
    /// Everywhere else that the same contents are saved.
    pub also_in: Vec<In>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_searched: Vec<NotSearched>,
}

/// Its own path is only the last part of the whole one, by the same name.
fn without_path<S: Serializer>(inner: &Inner, to: S) -> Result<S::Ok, S::Error> {
    let mut inner = to_value(inner).map_err(serde::ser::Error::custom)?;
    if let Value::Object(fields) = &mut inner {
        fields.remove("path");
    }
    inner.serialize(to)
}

/// A file, by where it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct In {
    pub bundle: String,
    pub id: u64,
    pub path: Vec<String>,
}

const ORDER: [By; 3] = [By::Name, By::Text, By::Folders];

/// The three kinds of hits, as SQLite is asked for them.
struct Asked {
    tags: Option<String>,
    all: Option<String>,
}

impl Asked {
    /// None when that would find nothing, or simply everything.
    fn new(query: &Query, wanted: Option<&Wanted>) -> Option<Self> {
        let tags = tags(query.kind, query.not_saved);
        let tags = tags.split_whitespace().map(|tag| format!("\"{tag}\""));
        let tags: Vec<_> = tags.collect();
        let asked = Self {
            tags: (!tags.is_empty()).then(|| tags.join(" AND ")),
            all: wanted.map(Wanted::expression),
        };
        let has_words = !query.words.trim().is_empty();
        let finds = asked.all.is_some() || asked.tags.is_some() && !has_words;
        finds.then_some(asked)
    }

    /// Everything that has the words in one of these.
    fn within(&self, columns: &str) -> String {
        let all = self.all.as_ref();
        let all = all.map(|all| format!("({{{columns}}} : ({all}))"));
        let tags = self.tags.as_ref();
        let tags = tags.map(|tags| format!("({{tags}} : ({tags}))"));
        let both: Vec<_> = all.into_iter().chain(tags).collect();
        format!("({})", both.join(" AND "))
    }

    fn up_to(&self, by: By) -> String {
        self.within(match by {
            By::Name => "name",
            By::Text => "name text",
            By::Folders => "name text folders",
        })
    }

    fn only(&self, by: By) -> String {
        match by {
            By::Name => self.up_to(By::Name),
            By::Text => format!("{} NOT {}", self.up_to(By::Text), self.up_to(By::Name)),
            By::Folders => format!("{} NOT {}", self.up_to(By::Folders), self.up_to(By::Text)),
        }
    }
}

impl Search<'_> {
    pub fn find(&self, query: &Query) -> Result<Hits, SearchError> {
        let waiting = Parts::waiting(&self.journal)?;
        let mut ready = self.ready_for(query.bundle.as_deref())?;
        let wanted = Wanted::new(&query.words);
        let Some(asked) = Asked::new(query, wanted.as_ref()) else {
            return Ok(Hits {
                hits: Vec::new(),
                bundles: Vec::new(),
                next: None,
                waiting,
                not_searched: ready.not,
            });
        };
        // Whatever turns out to be damaged is left out, and it starts again.
        loop {
            let counts = self.each(&ready.parts, |_, _, db| count(db, &asked))?;
            let Some(counts) = all_of(counts, &mut ready) else {
                continue;
            };
            let (pages, next) = pages(&counts, query.after, query.limit);
            let parts: Vec<_> = pages
                .iter()
                .map(|page| ready.parts[page.part].clone())
                .collect();
            let done = self.each(&parts, |n, part, db| {
                hits(part, db, &pages[n], &asked, wanted.as_ref())
            })?;
            let mut bad = Vec::new();
            let mut hits = Vec::new();
            for (page, done) in pages.iter().zip(done) {
                match done {
                    Ok(done) => hits.extend(done),
                    Err(why) => bad.push((page.part, why)),
                }
            }
            if !bad.is_empty() {
                ready.without(bad);
                continue;
            }
            hits.sort_by_key(|(at, _)| *at);
            let mut bundles: Vec<Place> = Vec::new();
            for (part, counts) in ready.parts.iter().zip(&counts) {
                let files = counts.iter().sum();
                match bundles.last_mut().filter(|last| last.bundle == part.bundle) {
                    Some(last) => last.files += files,
                    None => bundles.push(Place {
                        bundle: part.bundle.clone(),
                        files,
                    }),
                }
            }
            bundles.retain(|place| place.files > 0);
            return Ok(Hits {
                hits: hits.into_iter().map(|(_, hit)| hit).collect(),
                bundles,
                next,
                waiting,
                not_searched: ready.not,
            });
        }
    }

    /// Every bundle, or only this one.
    fn ready_for(&self, bundle: Option<&str>) -> Result<Ready, SearchError> {
        let mut ready = self.ready()?;
        if let Some(bundle) = bundle {
            ready.parts.retain(|part| part.bundle == bundle);
            ready.not.retain(|not| not.bundle == bundle);
            if ready.parts.is_empty() && ready.not.is_empty() {
                return Err(SearchError::NoSuchBundle);
            }
        }
        Ok(ready)
    }

    /// Everything about one file, by its number.
    pub fn about(&self, bundle: &str, id: u64) -> Result<About, SearchError> {
        let mut ready = self.ready()?;
        let (part, (around, inner, found, path, sha256)) =
            self.one(&ready, bundle, |part, db| {
                let Some((content, found, sha256)) = file(part, db, id)? else {
                    return Ok(None);
                };
                let path = path(db, &mut part.contents()?, &content)?;
                let (around, inner) = in_its_folder(part, db, content, found.as_ref())?;
                Ok(Some((around, inner, found, path, sha256)))
            })?;
        let mut also_in = Vec::new();
        if let Some(sha256) = sha256 {
            let done = self.each(&ready.parts, |_, part, db| same(part, db, &sha256))?;
            let mut bad = Vec::new();
            for (n, done) in done.into_iter().enumerate() {
                match done {
                    Ok(done) => also_in.extend(done),
                    Err(why) => bad.push((n, why)),
                }
            }
            ready.without(bad);
            also_in.retain(|other| (other.bundle != part.bundle) || other.id != id);
        }
        Ok(About {
            bundle: part.bundle,
            path,
            around,
            inner,
            found,
            also_in,
            not_searched: ready.not,
        })
    }

    /// A small picture of a file, as a JPEG.
    pub fn preview(&self, bundle: &str, id: u64) -> Result<Vec<u8>, SearchError> {
        let ready = self.ready()?;
        let (_, preview) = self.one(&ready, bundle, |part, db| {
            let Some((_, found, _)) = file(part, db, id)? else {
                return Ok(None);
            };
            let preview = found.map(|found| part.preview(&found)).transpose()?;
            Ok(Some(preview.flatten()))
        })?;
        preview.ok_or(SearchError::NoPreview)
    }

    pub(crate) fn one<T: Send>(
        &self,
        ready: &Ready,
        bundle: &str,
        act: impl Fn(&Part, &Connection) -> Result<Option<T>, Trouble> + Sync,
    ) -> Result<(Part, T), SearchError> {
        let parts: Vec<_> = ready
            .parts
            .iter()
            .filter(|part| part.bundle == bundle)
            .cloned()
            .collect();
        // One that went to the Trash in the meantime isn't damaged.
        let not_searched = |why| match is_gone(&self.journal, bundle) {
            true => SearchError::NoSuchBundle,
            false => SearchError::NotSearched(why),
        };
        if let Some(not) = ready.not.iter().find(|not| not.bundle == bundle) {
            return Err(not_searched(not.why));
        }
        if parts.is_empty() {
            return Err(SearchError::NoSuchBundle);
        }
        for (part, done) in parts
            .iter()
            .zip(self.each(&parts, |_, part, db| act(part, db))?)
        {
            if let Some(done) = done.map_err(not_searched)? {
                return Ok((part.clone(), done));
            }
        }
        Err(SearchError::NoSuchFile)
    }
}

/// All of them, or none when some are bad. Then those are left out.
fn all_of<T>(done: Vec<Result<T, crate::Why>>, ready: &mut Ready) -> Option<Vec<T>> {
    let (mut all, mut bad) = (Vec::new(), Vec::new());
    for (n, done) in done.into_iter().enumerate() {
        match done {
            Ok(done) => all.push(done),
            Err(why) => bad.push((n, why)),
        }
    }
    if bad.is_empty() {
        return Some(all);
    }
    ready.without(bad);
    None
}

/// How many there are of each kind of hit.
fn count(db: &Connection, asked: &Asked) -> Result<[u64; 3], Trouble> {
    let mut count = db.prepare("SELECT count(*) FROM words WHERE words MATCH ?")?;
    let (mut counts, mut before) = ([0; 3], 0);
    for (counts, by) in counts.iter_mut().zip(ORDER) {
        let up_to: u64 = count.query_row([asked.up_to(by)], |row| number(row, 0))?;
        *counts = up_to.saturating_sub(before);
        before = up_to;
    }
    Ok(counts)
}

/// What a page has of one part: for each kind of hit how many to pass over, how
/// many to take, and where they come on the page.
struct Page {
    part: usize,
    take: Vec<(By, u64, u64, u64)>,
}

fn pages(counts: &[[u64; 3]], after: u64, limit: u64) -> (Vec<Page>, Option<u64>) {
    let (mut pages, mut at) = (Vec::<Page>::new(), 0_u64);
    let end = after.saturating_add(limit);
    for (n, by) in ORDER.into_iter().enumerate() {
        for (part, counts) in counts.iter().enumerate() {
            let (from, to) = (at.max(after), (at + counts[n]).min(end));
            if from < to {
                let take = (by, from - at, to - from, from - after);
                match pages.iter_mut().find(|page| page.part == part) {
                    Some(page) => page.take.push(take),
                    None => pages.push(Page {
                        part,
                        take: vec![take],
                    }),
                }
            }
            at += counts[n];
        }
    }
    (pages, (at > end).then_some(end))
}

fn hits(
    part: &Part,
    db: &Connection,
    page: &Page,
    asked: &Asked,
    wanted: Option<&Wanted>,
) -> Result<Vec<(u64, Hit)>, Trouble> {
    let mut find =
        db.prepare("SELECT rowid FROM words WHERE words MATCH ? ORDER BY rowid LIMIT ? OFFSET ?")?;
    let (mut contents, mut hits) = (part.contents()?, Vec::new());
    for (by, skip, take, at) in &page.take {
        let ids = find.query_map((asked.only(*by), signed(*take), signed(*skip)), |row| {
            number(row, 0)
        })?;
        let ids: Vec<u64> = ids.collect::<Result<_, _>>()?;
        for (n, id) in ids.into_iter().enumerate() {
            let (content, found, _) =
                file(part, db, id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
            let path = path(db, &mut contents, &content)?;
            let open = open_of(part, db, &content)?;
            let text = found.as_ref().and_then(|found| found.text.as_deref());
            let line = text
                .filter(|_| *by != By::Name)
                .and_then(|text| wanted?.line(text));
            let entry = content.entry;
            hits.push((
                at + n as u64,
                Hit {
                    bundle: part.bundle.clone(),
                    id,
                    path,
                    open,
                    what: entry.what,
                    kind: entry.kind,
                    size: entry.size,
                    modified: entry.modified,
                    preview: found.as_ref().is_some_and(|found| found.preview.is_some()),
                    taken: found.and_then(|found| found.taken),
                    problem: entry.problem,
                    not_saved: content.not_saved,
                    by: *by,
                    line,
                },
            ));
        }
    }
    Ok(hits)
}

type OfFile = (Content, Option<Found>, Option<Vec<u8>>);

fn file(part: &Part, db: &Connection, id: u64) -> Result<Option<OfFile>, Trouble> {
    let mut row = db.prepare_cached("SELECT line, sha256, found FROM file WHERE id = ?")?;
    let row = row.query_row([signed(id)], |row| {
        let found = row.get::<_, Option<i64>>(2)?.is_some();
        let found = found.then(|| number(row, 2)).transpose()?;
        Ok((number(row, 0)?, row.get(1)?, found))
    });
    let Some((line, sha256, found)) = row.optional()? else {
        return Ok(None);
    };
    let content = part.contents()?.at(line)?;
    let found = found.map(|at| part.found()?.at(at)).transpose()?;
    Ok(Some((content, found, sha256)))
}

/// Through every container it's in, from the outside in.
fn path(
    db: &Connection,
    contents: &mut Lines<Content>,
    content: &Content,
) -> Result<Vec<String>, Trouble> {
    let mut line = db.prepare_cached("SELECT line FROM file WHERE id = ?")?;
    let mut path = vec![content.entry.path.clone()];
    let (mut id, mut parent) = (content.entry.id, content.entry.parent);
    while let Some(around) = parent {
        // A container's number is lower than those of what's in it.
        if around >= id {
            return Err(io::Error::from(io::ErrorKind::InvalidData).into());
        }
        let container = contents.at(line.query_row([signed(around)], |row| number(row, 0))?)?;
        path.push(container.entry.path);
        (id, parent) = (around, container.entry.parent);
    }
    path.reverse();
    Ok(path)
}

/// Where a file is, by its number.
pub(crate) fn place(
    part: &Part,
    db: &Connection,
    contents: &mut Lines<Content>,
    id: u64,
) -> Result<In, Trouble> {
    let mut line = db.prepare_cached("SELECT line FROM file WHERE id = ?")?;
    let content = contents.at(line.query_row([signed(id)], |row| number(row, 0))?)?;
    Ok(In {
        bundle: part.bundle.clone(),
        id,
        path: path(db, contents, &content)?,
    })
}

fn same(part: &Part, db: &Connection, sha256: &[u8]) -> Result<Vec<In>, Trouble> {
    let mut find = db.prepare("SELECT id FROM file WHERE sha256 = ? ORDER BY id")?;
    let ids = find.query_map([sha256], |row| number(row, 0))?;
    let ids: Vec<u64> = ids.collect::<Result<_, _>>()?;
    let mut contents = part.contents()?;
    let place = |id| place(part, db, &mut contents, id);
    ids.into_iter().map(place).collect()
}
