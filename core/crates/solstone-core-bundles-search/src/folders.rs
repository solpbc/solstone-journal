// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Going through a bundle folder by folder. A list only has whole paths, so
//! the folders are worked out while its search file is made.

use std::fmt;
use std::str::FromStr;

use rusqlite::{Connection, OptionalExtension, Statement, Transaction, params};
use serde::{Serialize, Serializer};
use solstone_core_bundles::{Content, Found, Part, Problem, What, Why};

use crate::index::{Ready, Trouble, number, signed};
use crate::{Search, SearchError};

/// A path can go on forever. Whatever is deeper than this has the rest of its
/// path for a name.
const DEEP: usize = 64;

/// The first one is the bundle's own top, and so is the first of a container.
pub(crate) const SCHEMA: &str = "
    CREATE TABLE folder (
        id INTEGER PRIMARY KEY,
        around INTEGER NOT NULL,
        container INTEGER,
        name TEXT NOT NULL,
        files INTEGER NOT NULL DEFAULT 0,
        line INTEGER,
        UNIQUE (around, name)
    );
    CREATE UNIQUE INDEX top ON folder (container) WHERE container IS NOT NULL;
    INSERT INTO folder (id, around, name) VALUES (1, 0, '');
";
const TOP: i64 = 1;

/// Something that can be opened, by what the last answer called it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open {
    batch: u32,
    folder: i64,
}

impl fmt::Display for Open {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "{}-{}", self.batch, self.folder)
    }
}

impl FromStr for Open {
    type Err = ();

    fn from_str(said: &str) -> Result<Self, ()> {
        let (batch, folder) = said.split_once('-').ok_or(())?;
        let (batch, folder) = (batch.parse(), folder.parse());
        match (batch, folder) {
            (Ok(batch), Ok(folder)) => Ok(Self { batch, folder }),
            _ => Err(()),
        }
    }
}

impl Serialize for Open {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(self)
    }
}

/// One folder, or one container.
#[derive(Debug, Serialize)]
pub struct Inside {
    /// The way back up, from the outside in. The last one is this one.
    #[serde(rename = "in")]
    pub around: Vec<Around>,
    /// Folders by name, then files in the order of the list.
    pub entries: Vec<Row>,
    /// Go on after this many.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Around {
    /// A folder, or a file that has others in it.
    pub what: What,
    pub open: Open,
    pub name: String,
    /// Why not all that's in it is here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Row {
    Folder(Folder),
    File(Box<Inner>),
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Folder {
    pub what: What,
    pub open: Open,
    pub name: String,
    /// In it at every depth, and not what's in containers there.
    pub files: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
    /// No place has it, and the owner went on without it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub not_saved: bool,
}

#[derive(Debug, Serialize)]
pub struct Inner {
    /// Its path ends with this.
    pub name: String,
    /// When there's something in it to go through.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<Open>,
    pub preview: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_text: Option<Why>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_preview: Option<Why>,
    #[serde(flatten)]
    pub content: Content,
}

impl Inner {
    fn new(content: Content, found: Option<&Found>, open: Option<Open>) -> Self {
        Self {
            name: names(&content.entry.path).pop().unwrap_or("").to_owned(),
            open,
            preview: found.is_some_and(|found| found.preview.is_some()),
            no_text: found.and_then(|found| found.no_text),
            no_preview: found.and_then(|found| found.no_preview),
            content,
        }
    }
}

/// Works out the folders while a search file is made.
pub(crate) struct Folders<'t> {
    find: Statement<'t>,
    top: Statement<'t>,
    add: Statement<'t>,
    count: Statement<'t>,
    line: Statement<'t>,
    /// The last one and what's around it. Lists go from folder to folder.
    last: Vec<(String, i64)>,
    container: Option<u64>,
    files: u64,
}

impl<'t> Folders<'t> {
    pub(crate) fn new(all: &'t Transaction<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            find: all.prepare("SELECT id FROM folder WHERE around = ? AND name = ?")?,
            top: all.prepare("SELECT id FROM folder WHERE container = ?")?,
            add: all.prepare("INSERT INTO folder (around, container, name) VALUES (?, ?, ?)")?,
            count: all.prepare("UPDATE folder SET files = files + ? WHERE id = ?")?,
            line: all.prepare("UPDATE folder SET line = ? WHERE id = ?")?,
            last: vec![(String::new(), TOP)],
            container: None,
            files: 0,
        })
    }

    /// The folder that a file is in, or none for a folder.
    pub(crate) fn of(&mut self, content: &Content, line: u64) -> rusqlite::Result<Option<i64>> {
        let entry = &content.entry;
        let mut parts = names(&entry.path);
        let is_folder = entry.what == What::Folder;
        if is_folder {
            parts.retain(|name| !name.is_empty());
        } else {
            parts.pop();
        }
        let folder = self.reach(entry.parent, &parts)?;
        if is_folder {
            self.line.execute((signed(line), folder))?;
            return Ok(None);
        }
        self.files += u64::from(entry.what == What::File);
        Ok(Some(folder))
    }

    fn reach(&mut self, container: Option<u64>, parts: &[&str]) -> rusqlite::Result<i64> {
        if self.container != container {
            self.counted()?;
            let top = match container {
                None => TOP,
                // There's nothing around one. Its own number keeps it apart.
                Some(id) => match self
                    .top
                    .query_row([signed(id)], |row| row.get(0))
                    .optional()?
                {
                    Some(top) => top,
                    None => self.add.insert((-1 - signed(id), signed(id), ""))?,
                },
            };
            self.last = vec![(String::new(), top)];
            self.container = container;
        }
        let inside = self.last[1..].iter().map(|(name, _)| name.as_str());
        let same = inside.zip(parts).take_while(|(a, b)| a == *b).count();
        if same + 1 < self.last.len() || same < parts.len() {
            self.counted()?;
            self.last.truncate(same + 1);
        }
        for name in &parts[same..] {
            let around = self.here();
            let there = self.find.query_row((around, name), |row| row.get(0));
            let id = match there.optional()? {
                Some(id) => id,
                None => self.add.insert((around, None::<i64>, name))?,
            };
            self.last.push(((*name).to_owned(), id));
        }
        Ok(self.here())
    }

    fn here(&self) -> i64 {
        self.last.last().map_or(TOP, |(_, id)| *id)
    }

    /// Writes down how many files the last one had.
    fn counted(&mut self) -> rusqlite::Result<()> {
        let files = std::mem::take(&mut self.files);
        if files > 0 {
            self.count.execute((signed(files), self.here()))?;
        }
        Ok(())
    }

    /// Each folder counts what's in the ones inside it too. Those come later,
    /// so this goes backwards.
    pub(crate) fn finish(
        mut self,
        all: &Transaction<'_>,
        may_go_on: impl Fn() -> Result<(), Trouble>,
    ) -> Result<(), Trouble> {
        self.counted()?;
        let last: i64 = all.query_row("SELECT max(id) FROM folder", [], |row| row.get(0))?;
        let mut up = all.prepare(
            "UPDATE folder SET files = files + (SELECT files FROM folder WHERE id = ?1)
             WHERE id = (SELECT around FROM folder WHERE id = ?1)",
        )?;
        for id in (TOP + 1..=last).rev() {
            if id % 1024 == 0 {
                may_go_on()?;
            }
            up.execute([id])?;
        }
        all.execute(
            "CREATE INDEX inside ON file (folder) WHERE folder IS NOT NULL",
            [],
        )?;
        Ok(())
    }
}

/// A path's folders and the name at its end.
fn names(path: &str) -> Vec<&str> {
    let mut left = path.trim_matches('/');
    let mut names = Vec::new();
    while names.len() + 1 < DEEP
        && let Some((name, rest)) = left.split_once('/')
    {
        // Two slashes in a row are one, and `.` is where it is already.
        if !matches!(name, "" | ".") {
            names.push(name);
        }
        left = rest.trim_start_matches('/');
    }
    names.push(if left == "." { "" } else { left });
    names
}

impl Search<'_> {
    /// One folder or container of a saved bundle, or its top.
    pub fn inside(
        &self,
        bundle: &str,
        open: Option<Open>,
        after: u64,
        limit: u64,
    ) -> Result<Inside, SearchError> {
        let mut ready: Ready = self.ready()?;
        if let Some(open) = open {
            ready
                .parts
                .retain(|part| part.bundle != bundle || part.number == open.batch);
        }
        let (_, inside) = self.one(&ready, bundle, |part, db| {
            let folder = open.map_or(TOP, |open| open.folder);
            look(part, db, folder, after, limit)
        })?;
        Ok(inside)
    }
}

fn look(
    part: &Part,
    db: &Connection,
    folder: i64,
    after: u64,
    limit: u64,
) -> Result<Option<Inside>, Trouble> {
    let batch = part.number;
    let named = |folder| Open { batch, folder };
    let Some(around) = way_up(part, db, folder)? else {
        return Ok(None);
    };
    let mut contents = part.contents()?;
    let folders = "SELECT count(*) FROM folder WHERE around = ?";
    let folders: u64 = db.query_row(folders, [folder], |row| number(row, 0))?;
    let mut entries = Vec::new();
    let mut find = db.prepare(
        "SELECT id, name, files, line FROM folder WHERE around = ? ORDER BY name LIMIT ? OFFSET ?",
    )?;
    // One more says whether there are any.
    let wanted = limit.saturating_add(1);
    let mut rows = find.query(params![folder, signed(wanted), signed(after)])?;
    while let Some(row) = rows.next()? {
        let line = row.get::<_, Option<i64>>(3)?.is_some();
        let line = line.then(|| number(row, 3)).transpose()?;
        let entry = line.map(|line| contents.at(line)).transpose()?;
        entries.push(Row::Folder(Folder {
            what: What::Folder,
            open: named(row.get(0)?),
            name: row.get(1)?,
            files: number(row, 2)?,
            problem: entry.as_ref().and_then(|content| content.entry.problem),
            not_saved: entry.is_some_and(|content| content.not_saved),
        }));
    }
    let left = wanted - entries.len() as u64;
    if left > 0 {
        let mut insides = part.found()?;
        let mut find = db.prepare(
            "SELECT file.line, file.found, folder.id FROM file
             LEFT JOIN folder ON folder.container = file.id
             WHERE file.folder = ? ORDER BY file.id LIMIT ? OFFSET ?",
        )?;
        let skip = after.saturating_sub(folders);
        let mut rows = find.query(params![folder, signed(left), signed(skip)])?;
        while let Some(row) = rows.next()? {
            let content = contents.at(number(row, 0)?)?;
            let found = row.get::<_, Option<i64>>(1)?.is_some();
            let found: Option<Found> = match found {
                true => Some(insides.at(number(row, 1)?)?),
                false => None,
            };
            let open = row.get::<_, Option<i64>>(2)?.map(named);
            let inner = Inner::new(content, found.as_ref(), open);
            entries.push(Row::File(Box::new(inner)));
        }
    }
    let is_more = entries.len() as u64 > limit;
    entries.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    Ok(Some(Inside {
        around,
        entries,
        next: is_more.then(|| after + limit),
    }))
}

/// The top of what's in a container, when there is anything.
fn top_of(db: &Connection, container: u64) -> Result<Option<i64>, Trouble> {
    let mut find = db.prepare_cached("SELECT id FROM folder WHERE container = ?")?;
    let top = find.query_row([signed(container)], |row| row.get(0));
    Ok(top.optional()?)
}

/// What can be opened of something, and the folder that it's in.
fn whereabouts(db: &Connection, content: &Content) -> Result<(Option<i64>, i64), Trouble> {
    let entry = &content.entry;
    if entry.what != What::Folder {
        let mut find = db.prepare_cached("SELECT folder FROM file WHERE id = ?")?;
        let folder: Option<i64> = find.query_row([signed(entry.id)], |row| row.get(0))?;
        return Ok((top_of(db, entry.id)?, folder.unwrap_or(TOP)));
    }
    let mut at = match entry.parent {
        Some(container) => top_of(db, container)?,
        None => Some(TOP),
    };
    let mut around = at.unwrap_or(TOP);
    let mut find = db.prepare_cached("SELECT id FROM folder WHERE around = ? AND name = ?")?;
    for name in names(&entry.path)
        .into_iter()
        .filter(|name| !name.is_empty())
    {
        let Some(here) = at else {
            break;
        };
        around = here;
        at = find.query_row((here, name), |row| row.get(0)).optional()?;
    }
    Ok((at, around))
}

/// What opens something, when there's anything in it.
pub(crate) fn open_of(
    part: &Part,
    db: &Connection,
    content: &Content,
) -> Result<Option<Open>, Trouble> {
    let batch = part.number;
    let (open, _) = whereabouts(db, content)?;
    Ok(open.map(|folder| Open { batch, folder }))
}

/// Something as it is in its folder, and the way there.
pub(crate) fn in_its_folder(
    part: &Part,
    db: &Connection,
    content: Content,
    found: Option<&Found>,
) -> Result<(Vec<Around>, Inner), Trouble> {
    let batch = part.number;
    let (open, around) = whereabouts(db, &content)?;
    let way = way_up(part, db, around)?.unwrap_or_default();
    let open = open.map(|folder| Open { batch, folder });
    Ok((way, Inner::new(content, found, open)))
}

/// Everything around a folder, through every container.
fn way_up(part: &Part, db: &Connection, folder: i64) -> Result<Option<Vec<Around>>, Trouble> {
    let batch = part.number;
    let mut contents = part.contents()?;
    let mut find = db.prepare("SELECT around, name, container, line FROM folder WHERE id = ?")?;
    let mut holder = db.prepare("SELECT line, folder FROM file WHERE id = ?")?;
    let mut way = Vec::new();
    let mut at = folder;
    loop {
        let row = find.query_row([at], |row| {
            let (around, name): (i64, String) = (row.get(0)?, row.get(1)?);
            let line = row.get::<_, Option<i64>>(3)?.is_some();
            let line = line.then(|| number(row, 3)).transpose()?;
            Ok((around, name, row.get::<_, Option<i64>>(2)?, line))
        });
        let Some((around, mut name, container, line)) = row.optional()? else {
            return Ok(None);
        };
        let own = line.map(|line| contents.at(line)).transpose()?;
        let mut problem = own.and_then(|content| content.entry.problem);
        let (open, mut what) = (Open { batch, folder: at }, What::Folder);
        let up = match container {
            Some(container) => {
                let (line, folder) = holder.query_row([container], |row| {
                    Ok((number(row, 0)?, row.get::<_, Option<i64>>(1)?))
                })?;
                let content = contents.at(line)?;
                name = names(&content.entry.path).pop().unwrap_or("").to_owned();
                (what, problem) = (content.entry.what, content.entry.problem);
                folder.unwrap_or(TOP)
            }
            None => around,
        };
        if at == TOP {
            break;
        }
        way.push(Around {
            what,
            open,
            name,
            problem,
        });
        // Whatever is around something has a lower number, or holds it.
        if way.len() > 100_000 {
            return Err(rusqlite::Error::QueryReturnedNoRows.into());
        }
        at = up;
    }
    way.reverse();
    Ok(Some(way))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_has_names() {
        for (path, is) in [
            ("a.txt", &["a.txt"][..]),
            ("a/b/c.txt", &["a", "b", "c.txt"]),
            ("/a//b/", &["a", "b"]),
            ("../a", &["..", "a"]),
            ("./a/./b.txt", &["a", "b.txt"]),
            ("./", &[""]),
            ("", &[""]),
            ("///", &[""]),
        ] {
            assert_eq!(names(path), is, "{path}");
        }
        let deep = "a/".repeat(1000) + "b";
        let names = names(&deep);
        assert_eq!(names.len(), DEEP);
        assert_eq!(names.concat().len(), 63 + 2 * 937 + 1);
    }

    #[test]
    fn what_can_be_opened() {
        let open = Open {
            batch: 1,
            folder: 70,
        };
        assert_eq!(open.to_string().parse(), Ok(open));
        for said in ["", "1", "1-", "-1", "a-1", "1-a", "1-2-3"] {
            assert_eq!(said.parse::<Open>(), Err(()), "{said}");
        }
    }
}
