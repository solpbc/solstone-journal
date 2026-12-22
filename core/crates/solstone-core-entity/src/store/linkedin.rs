// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a LinkedIn import knows about a person: that they connected, and when.
//!
//! The fact is read from the connection's own record each time it is shown and
//! never written beside the person. So it leaves and returns with the import,
//! and follows the person through a merge or a rename by name alone.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_entity_matching::normalize_resolution_query;
use solstone_core_journal_io::{JsonWriteOptions, LockOptions, hold_lock, write_json};

use super::{JournalEntity, identity_is_principal, live_journal_entities};

pub const STREAM: &str = "import.linkedin";
/// One day's connections, one record a line, and the same as text for search.
pub use solstone_core_format::content::segment_items::{
    CONNECTIONS_PASSAGE, CONNECTIONS_ROWS as CONNECTIONS_FILE,
};
/// This journal's own hashing key, and the owner's "not them" answers.
const STATE_FILE: &str = "config/linkedin-connections.json";

/// One connection as LinkedIn listed it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    pub first: String,
    pub last: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// The day they connected, `YYYYMMDD`.
    pub day: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub company: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// The day of the export, which is when company and title were true.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub exported: String,
}

/// How a connection is remembered where its name must not be readable.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marks {
    /// The profile link's hash; empty when the export gave none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// The name and day's hash; empty when the export gave no name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

impl Marks {
    /// The same connection, by its link or by its name and day.
    #[must_use]
    pub fn meets(&self, other: &Self) -> bool {
        (!self.link.is_empty() && self.link == other.link)
            || (!self.name.is_empty() && self.name == other.name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct NotThem {
    entity: String,
    #[serde(flatten)]
    marks: Marks,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct State {
    key: String,
    #[serde(default)]
    not_them: Vec<NotThem>,
}

/// A random value only this journal holds. A hash made with it says nothing to
/// anyone who guesses at names elsewhere.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    #[must_use]
    pub fn hash(&self, parts: &[&str]) -> String {
        let mut hash = Sha256::new();
        hash.update(self.0.as_bytes());
        for part in parts {
            hash.update([0]);
            hash.update(part.as_bytes());
        }
        format!("{:x}", hash.finalize())
    }

    #[must_use]
    pub fn marks(&self, connection: &Connection) -> Marks {
        let link = plain_link(&connection.link);
        let name = normalize_resolution_query(&format!("{} {}", connection.first, connection.last));
        Marks {
            link: if link.is_empty() {
                String::new()
            } else {
                self.hash(&["link", &link])
            },
            name: if name.is_empty() {
                String::new()
            } else {
                self.hash(&["name", &name, &connection.day])
            },
        }
    }
}

/// A profile address without what varies between exports of the same one.
fn plain_link(link: &str) -> String {
    let link = link.trim().to_lowercase();
    let link = link.split(['?', '#']).next().unwrap_or_default();
    let link = link.split_once("://").map_or(link, |(_, rest)| rest);
    link.strip_prefix("www.")
        .unwrap_or(link)
        .trim_end_matches('/')
        .to_owned()
}

fn failed(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(error.to_string())
}

fn read_state(journal: &Path) -> io::Result<Option<State>> {
    match std::fs::read(journal.join(STATE_FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(failed),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Change the state under its lock, making the key the first time.
fn with_state<T>(journal: &Path, change: impl FnOnce(&mut State) -> T) -> io::Result<T> {
    let path = journal.join(STATE_FILE);
    let _lock = hold_lock(&path, LockOptions::default()).map_err(failed)?;
    let held = read_state(journal)?;
    let mut state = held.clone().unwrap_or_default();
    if state.key.is_empty() {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(failed)?;
        state.key = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    }
    let out = change(&mut state);
    if held.as_ref() != Some(&state) {
        write_json(
            &path,
            &state,
            JsonWriteOptions {
                mode: Some(0o600),
                ..JsonWriteOptions::default()
            },
        )
        .map_err(failed)?;
    }
    Ok(out)
}

/// This journal's key, made the first time it is asked for.
pub fn ensure_key(journal: &Path) -> io::Result<Key> {
    if let Some(state) = read_state(journal)?
        && !state.key.is_empty()
    {
        return Ok(Key(state.key));
    }
    with_state(journal, |state| Key(state.key.clone()))
}

/// A person's fact: the record it is read from and where that record is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub connection: Connection,
    pub day: String,
    pub segment: String,
}

/// Every way a connection's full name is written: either order, with a space
/// or without. `None` unless both names are there.
fn written(connection: &Connection) -> Option<BTreeSet<String>> {
    let first = normalize_resolution_query(&connection.first);
    let last = normalize_resolution_query(&connection.last);
    if first.is_empty() || last.is_empty() || (first == "linkedin" && last == "member") {
        return None;
    }
    let mut names = BTreeSet::new();
    for (a, b) in [(&first, &last), (&last, &first)] {
        names.insert(format!("{a} {b}"));
        names.insert(format!("{a}{b}").split_whitespace().collect());
    }
    Some(names)
}

fn names_of(entity: &JournalEntity) -> BTreeSet<String> {
    entity
        .value
        .get("name")
        .into_iter()
        .chain(
            entity
                .value
                .get("aka")
                .and_then(Value::as_array)
                .into_iter()
                .flatten(),
        )
        .filter_map(Value::as_str)
        .map(normalize_resolution_query)
        .filter(|name| !name.is_empty())
        .collect()
}

fn is_person(entity: &JournalEntity) -> bool {
    entity.value.get("type").and_then(Value::as_str) == Some("Person")
}

fn may_have_a_fact(entity: &JournalEntity) -> bool {
    is_person(entity)
        && entity.value.get("blocked").and_then(Value::as_bool) != Some(true)
        && !identity_is_principal(&entity.value)
}

/// How many people hold each name, whoever they are: a name shared with someone
/// blocked, or with the owner, is still shared.
fn people_by_name(people: &[(String, JournalEntity)]) -> HashMap<String, BTreeSet<usize>> {
    let mut by_name: HashMap<String, BTreeSet<usize>> = HashMap::new();
    for (at, (_, entity)) in people.iter().enumerate() {
        if is_person(entity) {
            for name in names_of(entity) {
                by_name.entry(name).or_default().insert(at);
            }
        }
    }
    by_name
}

#[derive(Clone, Debug)]
struct Placed {
    connection: Connection,
    day: String,
    segment: String,
}

/// Every connection record in the journal, by each way its name is written.
#[derive(Debug, Default)]
struct Lookup {
    placed: Vec<Placed>,
    by_name: HashMap<String, Vec<usize>>,
}

impl Lookup {
    fn new(placed: Vec<Placed>) -> Self {
        let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, row) in placed.iter().enumerate() {
            for name in written(&row.connection).unwrap_or_default() {
                by_name.entry(name).or_default().push(at);
            }
        }
        Self { placed, by_name }
    }

    /// The one connection any of these names is, or none when it is unclear
    /// which. The same connection read from two imports is one.
    fn only(&self, names: &BTreeSet<String>) -> Option<&Placed> {
        let found: BTreeSet<usize> = names
            .iter()
            .filter_map(|name| self.by_name.get(name))
            .flatten()
            .copied()
            .collect();
        let mut rows = found.into_iter().map(|at| &self.placed[at]);
        let first = rows.next()?;
        rows.all(|row| same(&row.connection, &first.connection))
            .then_some(first)
    }
}

fn same(a: &Connection, b: &Connection) -> bool {
    let (one, other) = (plain_link(&a.link), plain_link(&b.link));
    if one.is_empty() || other.is_empty() {
        a.day == b.day
    } else {
        one == other
    }
}

type Stamp = Vec<(PathBuf, u64, Option<SystemTime>)>;
type Lookups = HashMap<PathBuf, (Stamp, Arc<Lookup>)>;
static LOOKUPS: LazyLock<Mutex<Lookups>> = LazyLock::new(Default::default);

/// The connection files there now. Compared on every use, so files that came or
/// went without the importer, by sync or a restored backup, are noticed.
fn stamp(journal: &Path) -> io::Result<Stamp> {
    let mut found = Vec::new();
    let days = match std::fs::read_dir(journal.join("chronicle")) {
        Ok(days) => days,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(found),
        Err(error) => return Err(error),
    };
    for day in days {
        let day = day?;
        if day
            .file_name()
            .to_str()
            .is_none_or(|name| name.len() != 8 || !name.bytes().all(|byte| byte.is_ascii_digit()))
        {
            continue;
        }
        let segments = match std::fs::read_dir(day.path().join(STREAM)) {
            Ok(segments) => segments,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                continue;
            }
            Err(error) => return Err(error),
        };
        for segment in segments {
            let segment = segment?;
            // A segment part way through a delete is named with a dot.
            if segment.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let file = segment.path().join(CONNECTIONS_FILE);
            match std::fs::symlink_metadata(&file) {
                Ok(meta) if meta.is_file() => {
                    found.push((file, meta.len(), meta.modified().ok()));
                }
                _ => {}
            }
        }
    }
    found.sort();
    Ok(found)
}

fn read_records(file: &Path) -> io::Result<Vec<Placed>> {
    let segment = file.parent().unwrap_or(file);
    let part = |path: Option<&Path>| {
        path.and_then(Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    if segment.join("tombstone.json").exists() {
        return Ok(Vec::new());
    }
    let (day, name) = (
        part(segment.parent().and_then(Path::parent)),
        part(Some(segment)),
    );
    std::fs::read_to_string(file)?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            Ok(Placed {
                connection: serde_json::from_str(line).map_err(failed)?,
                day: day.clone(),
                segment: name.clone(),
            })
        })
        .collect()
}

fn lookup(journal: &Path) -> io::Result<Arc<Lookup>> {
    let now = stamp(journal)?;
    if now.is_empty() {
        return Ok(Arc::default());
    }
    if let Ok(held) = LOOKUPS.lock()
        && let Some((stamp, lookup)) = held.get(journal)
        && *stamp == now
    {
        return Ok(Arc::clone(lookup));
    }
    let mut placed = Vec::new();
    for (file, _, _) in &now {
        // A record that cannot be read could be a second person of the same
        // name, so an unreadable file leaves nobody with a fact.
        placed.extend(read_records(file)?);
    }
    let lookup = Arc::new(Lookup::new(placed));
    if let Ok(mut held) = LOOKUPS.lock() {
        held.insert(journal.to_owned(), (now, Arc::clone(&lookup)));
    }
    Ok(lookup)
}

/// The LinkedIn fact for one entity, if exactly one connection has exactly
/// their name, nobody else in the journal does, and the owner hasn't said it
/// is someone else.
pub fn fact(journal: &Path, entity_id: &str) -> io::Result<Option<Fact>> {
    let lookup = lookup(journal)?;
    if lookup.placed.is_empty() {
        return Ok(None);
    }
    let people = live_journal_entities(journal).map_err(failed)?;
    let Some((at, (_, entity))) = people
        .iter()
        .enumerate()
        .find(|(_, (_, entity))| entity.id == entity_id)
    else {
        return Ok(None);
    };
    if !may_have_a_fact(entity) {
        return Ok(None);
    }
    let Some(row) = lookup.only(&names_of(entity)) else {
        return Ok(None);
    };
    let names = written(&row.connection).unwrap_or_default();
    let shared = people.iter().enumerate().any(|(other, (_, entity))| {
        other != at && is_person(entity) && !names_of(entity).is_disjoint(&names)
    });
    if shared || said_not_them(journal, entity_id, &row.connection)? {
        return Ok(None);
    }
    // The lookup is only an index: what is shown comes from the file.
    let file = journal
        .join("chronicle")
        .join(&row.day)
        .join(STREAM)
        .join(&row.segment)
        .join(CONNECTIONS_FILE);
    Ok(read_records(&file)?
        .into_iter()
        .find(|now| now.connection == row.connection)
        .map(|now| Fact {
            connection: now.connection,
            day: now.day,
            segment: now.segment,
        }))
}

/// How many people the journal knows now would have a fact if these connections
/// were added to those already there.
pub fn people_matched(journal: &Path, new: &[Connection]) -> io::Result<usize> {
    let mut placed = lookup(journal)?.placed.clone();
    placed.extend(new.iter().map(|connection| Placed {
        connection: connection.clone(),
        day: connection.day.clone(),
        segment: String::new(),
    }));
    let lookup = Lookup::new(placed);
    let people = live_journal_entities(journal).map_err(failed)?;
    let by_name = people_by_name(&people);
    let mut matched = 0;
    for (at, (_, entity)) in people.iter().enumerate() {
        if !may_have_a_fact(entity) {
            continue;
        }
        let Some(row) = lookup.only(&names_of(entity)) else {
            continue;
        };
        // Only the ones this import would bring.
        if !row.segment.is_empty() {
            continue;
        }
        let shared = written(&row.connection)
            .unwrap_or_default()
            .iter()
            .filter_map(|name| by_name.get(name))
            .flatten()
            .any(|other| *other != at);
        if !shared && !said_not_them(journal, &entity.id, &row.connection)? {
            matched += 1;
        }
    }
    Ok(matched)
}

/// Who an id names now, following every merge.
fn survivor(merged: &BTreeMap<String, super::retired::MergedEntity>, id: &str) -> String {
    let mut id = id.to_owned();
    for _ in 0..=merged.len() {
        match merged.get(&id) {
            Some(entry) => id.clone_from(&entry.successor),
            None => break,
        }
    }
    id
}

fn said_not_them(journal: &Path, entity_id: &str, connection: &Connection) -> io::Result<bool> {
    let Some(state) = read_state(journal)?.filter(|state| !state.not_them.is_empty()) else {
        return Ok(false);
    };
    let marks = Key(state.key).marks(connection);
    let merged = super::retired::read_retired_entities(journal).merged();
    Ok(state
        .not_them
        .iter()
        .any(|said| said.marks.meets(&marks) && survivor(&merged, &said.entity) == entity_id))
}

/// The owner says the connection shown for this entity is someone else. `false`
/// when no connection is shown for them now.
pub fn not_them(journal: &Path, entity_id: &str) -> io::Result<bool> {
    let Some(fact) = fact(journal, entity_id)? else {
        return Ok(false);
    };
    with_state(journal, |state| {
        let said = NotThem {
            entity: entity_id.to_owned(),
            marks: Key(state.key.clone()).marks(&fact.connection),
        };
        if !state.not_them.contains(&said) {
            state.not_them.push(said);
        }
    })?;
    Ok(true)
}

fn forget(journal: &Path, goes: impl Fn(&NotThem) -> bool) -> io::Result<()> {
    if read_state(journal)?.is_none_or(|state| !state.not_them.iter().any(&goes)) {
        return Ok(());
    }
    with_state(journal, |state| state.not_them.retain(|said| !goes(said)))
}

/// Drop every answer about a person: they are being deleted for good, or the
/// owner took a "not them" back.
pub fn forget_person(journal: &Path, entity_id: &str) -> io::Result<()> {
    let merged = super::retired::read_retired_entities(journal).merged();
    forget(journal, |said| {
        said.entity == entity_id || survivor(&merged, &said.entity) == entity_id
    })
}

/// Drop every answer about connections whose import is being erased.
pub fn forget_connections(journal: &Path, gone: &[Marks]) -> io::Result<()> {
    let links: BTreeSet<&str> = gone.iter().map(|marks| marks.link.as_str()).collect();
    let names: BTreeSet<&str> = gone.iter().map(|marks| marks.name.as_str()).collect();
    forget(journal, |said| {
        (!said.marks.link.is_empty() && links.contains(said.marks.link.as_str()))
            || (!said.marks.name.is_empty() && names.contains(said.marks.name.as_str()))
    })
}

#[cfg(test)]
#[path = "linkedin_tests.rs"]
mod tests;
