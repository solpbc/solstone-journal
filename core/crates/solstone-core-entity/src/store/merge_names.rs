// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who an activity's `active_entities` names while one entity is merged into
//! another.
//!
//! That list holds the names the talents wrote, not ids, and two people can go
//! by one name. The record's own `participation` and `relations` say who was
//! there. A record they leave open is renamed only when nobody else could be
//! meant by the word.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_entity_matching::{entity_slug, normalize_resolution_query};

use super::retired::{MergeLogRow, deleted_entities, read_merge_log, read_retired_entities};

/// How an activity record names the entity merged away, and what it names the
/// survivor by from now on.
pub(crate) struct ActivityNames<'a> {
    pub source_id: &'a str,
    /// The source's name.
    pub source_names: &'a [String],
    pub target_id: &'a str,
    pub target_name: &'a str,
    /// Who else a record can mean by the source's name or id.
    pub others: &'a Others,
}

/// Everyone but the two entities of a merge, as far as a record can mean them
/// by the source's name or by its id. Read once, when the merge is planned.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Others {
    /// Ids merged into the source, and into the target, earlier.
    into_source: BTreeSet<String>,
    into_target: BTreeSet<String>,
    /// The ids the journal knows for anyone else.
    ids: BTreeSet<String>,
    /// By word, the ids of those whose name it is.
    named: BTreeMap<String, BTreeSet<String>>,
    /// By word, retired ids that are only its slug: a detection makes that id
    /// from the name it reads, so it doesn't say who was there.
    slugs: BTreeSet<(String, String)>,
    /// The words someone else can be meant by.
    shared: BTreeSet<String>,
}

/// One entity as its folder tells it.
pub(crate) struct Known {
    pub id: String,
    pub name: String,
    pub aka: Vec<String>,
}

fn fold_name(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Whether `id` is `slug`, or `slug_2` and on, as a second entity of a name gets.
fn is_slug_or_numbered(id: &str, slug: &str) -> bool {
    // An id that says its entity's type is the name's slug and an ending.
    if let Some(made_from) = solstone_core_entity_matching::typed_id_slug(id) {
        return made_from == slug;
    }
    id.strip_prefix(slug).is_some_and(|rest| {
        rest.is_empty()
            || rest.strip_prefix('_').is_some_and(|number| {
                !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
            })
    })
}

struct Word<'a> {
    folded: String,
    query: String,
    slug: String,
    written: &'a str,
    /// The source's id, not one of its names.
    is_id: bool,
}

impl Word<'_> {
    /// Whether whoever has `id` can have gone by this word. An id made from a
    /// name stays when the name changes.
    fn made(&self, id: &str) -> bool {
        if self.is_id {
            id == self.written
        } else {
            !self.slug.is_empty() && is_slug_or_numbered(id, &self.slug)
        }
    }
}

impl Others {
    /// `known` is every other entity the journal holds, `unread` whether a
    /// folder holds one that can't be read.
    ///
    /// # Errors
    ///
    /// When the record of merged and deleted entities can't be read. A merge
    /// is refused for that anyway, so its plan says so.
    pub(crate) fn read(
        journal: &Path,
        source_id: &str,
        source_names: &[String],
        target_id: &str,
        known: &[Known],
        unread: bool,
    ) -> Result<Self, String> {
        let mut words = std::iter::once(source_id)
            .chain(source_names.iter().map(String::as_str))
            .map(|written| Word {
                folded: fold_name(written),
                query: normalize_resolution_query(written),
                slug: entity_slug(written),
                written,
                is_id: false,
            })
            .filter(|word| !word.folded.is_empty())
            .collect::<Vec<_>>();
        if let Some(id) = words.first_mut().filter(|word| word.written == source_id) {
            id.is_id = true;
        }
        let mut others = Self::default();
        if unread {
            others.share(&words, |_| true);
        }
        let is_word = |word: &Word, name: &str| normalize_resolution_query(name) == word.query;
        for entity in known {
            // Two folders can say one id. The merge moves what names it.
            let merging = entity.id == source_id || entity.id == target_id;
            others.share(&words, |word| {
                (word.made(&entity.id) && (word.is_id || !merging))
                    || is_word(word, &entity.name)
                    || entity.aka.iter().any(|aka| is_word(word, aka))
            });
            if merging {
                continue;
            }
            others.ids.insert(entity.id.clone());
            for word in words.iter().filter(|word| is_word(word, &entity.name)) {
                others.name(word, &entity.id);
            }
        }

        let live = |id: &str| {
            id == source_id || id == target_id || known.iter().any(|entity| entity.id == id)
        };
        let deleted = deleted_entities(journal)?;
        for (id, dir) in &deleted {
            if live(id) {
                continue;
            }
            others.retire(&words, id, dir, None);
        }
        // By id: who it was merged into, its folder and its name.
        let mut merged = BTreeMap::<String, (String, String, Option<String>)>::new();
        match read_merge_log(journal) {
            Ok((rows, damaged)) => {
                for MergeLogRow {
                    source_id: id,
                    source_name: name,
                    target_id: into,
                    ..
                } in rows
                {
                    merged.insert(id.clone(), (into, id, name));
                }
                // A line that can't be read still shows who it is about.
                others.share(&words, |word| {
                    damaged.iter().any(|line| {
                        let line = line.to_lowercase();
                        line.contains(&word.folded) || line.contains(&word.slug)
                    })
                });
            }
            Err(_) => others.share(&words, |_| true),
        }
        for (id, entry) in read_retired_entities(journal).merged() {
            // An older entry has no name, where the log can.
            let logged = merged.remove(&id).and_then(|(_, _, name)| name);
            merged.insert(id, (entry.successor, entry.dir, entry.name.or(logged)));
        }
        for (id, dir) in &deleted {
            merged.remove(id);
            merged.remove(dir);
        }
        for (id, (into, dir, name)) in &merged {
            // An id that is live again is its own entity, whatever the log says.
            if live(id) {
                continue;
            }
            let mut last = into.as_str();
            for _ in 0..16 {
                if live(last) {
                    break;
                }
                let Some((next, ..)) = merged.get(last) else {
                    break;
                };
                last = next;
            }
            if last == source_id {
                others.into_source.insert(id.clone());
            } else if last == target_id {
                others.into_target.insert(id.clone());
            } else {
                others.retire(&words, id, dir, name.as_deref());
            }
        }
        Ok(others)
    }

    fn share(&mut self, words: &[Word], means: impl Fn(&Word) -> bool) {
        for word in words.iter().filter(|word| means(word)) {
            self.shared.insert(word.folded.clone());
        }
    }

    fn name(&mut self, word: &Word, id: &str) {
        self.named
            .entry(word.folded.clone())
            .or_default()
            .insert(id.to_owned());
    }

    /// Someone who isn't there anymore. A deleted one's name isn't kept, so
    /// only the id and folder made from it can tell.
    fn retire(&mut self, words: &[Word], id: &str, dir: &str, name: Option<&str>) {
        self.ids.insert(id.to_owned());
        for word in words {
            let named = name.is_some_and(|name| normalize_resolution_query(name) == word.query);
            if named || word.made(id) || word.made(dir) {
                self.shared.insert(word.folded.clone());
            }
            if id == word.slug {
                self.slugs.insert((word.folded.clone(), id.to_owned()));
            } else if named {
                self.name(word, id);
            }
        }
    }
}

/// The names in a record that have an id beside them.
fn linked(record: &Map<String, Value>) -> Vec<(String, &str)> {
    let rows = |list: &str| {
        record
            .get(list)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
    };
    rows("participation")
        .map(|row| (row, "name", "entity_id"))
        .chain(
            rows("relations")
                .flat_map(|row| [(row, "from", "from_entity_id"), (row, "to", "to_entity_id")]),
        )
        .filter_map(|(row, name, id)| {
            Some((
                fold_name(row.get(name).and_then(Value::as_str).unwrap_or_default()),
                row.get(id).and_then(Value::as_str)?,
            ))
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Means {
    Source,
    Another,
    Both,
}

impl ActivityNames<'_> {
    /// Who the record means by `word`, a name or id of the source.
    fn meant(&self, word: &str, linked: &[(String, &str)]) -> Means {
        let others = self.others;
        let source = linked.iter().any(|(name, id)| {
            *id == self.source_id
                || others.into_source.contains(*id)
                || (name == word && (*id == self.target_id || others.into_target.contains(*id)))
        });
        let another = linked.iter().any(|(name, id)| {
            others
                .named
                .get(word)
                .is_some_and(|named| named.contains(*id))
                || (name == word
                    && others.ids.contains(*id)
                    && !others.slugs.contains(&(word.to_owned(), (*id).to_owned())))
        });
        match (source, another) {
            (true, true) => Means::Both,
            (true, false) => Means::Source,
            (false, true) => Means::Another,
            (false, false) if others.shared.contains(word) => Means::Another,
            (false, false) => Means::Source,
        }
    }

    /// Rename the source to the survivor in one record's `active_entities`,
    /// and keep the survivor once when the record already named it. A word that
    /// is somebody else's stays, with the survivor beside it when the source
    /// was there too. Returns how many names this changed. Read before the
    /// record's ids are rewritten.
    pub(crate) fn rename_active(&self, record: &mut Map<String, Value>) -> usize {
        let source = std::iter::once(self.source_id)
            .chain(self.source_names.iter().map(String::as_str))
            .map(fold_name)
            .filter(|name| !name.is_empty())
            .collect::<HashSet<_>>();
        let Some(active) = record.get("active_entities").and_then(Value::as_array) else {
            return 0;
        };
        let target = fold_name(self.target_name);
        let has = |word: &str| {
            active
                .iter()
                .filter_map(Value::as_str)
                .any(|name| fold_name(name) == word)
        };
        let meant = {
            let linked = linked(record);
            source
                .iter()
                .filter(|word| has(word))
                .map(|word| (word.clone(), self.meant(word, &linked)))
                .collect::<BTreeMap<_, _>>()
        };
        let named = has(&target);
        let mut seen = HashSet::new();
        let mut changed = 0;
        let mut next = Vec::with_capacity(active.len() + 1);
        for value in active {
            let Some(name) = value.as_str() else {
                next.push(value.clone());
                continue;
            };
            let folded = fold_name(name);
            let means = meant.get(&folded).copied();
            if means == Some(Means::Source) {
                changed += 1;
                if seen.insert(target.clone()) {
                    next.push(Value::String(self.target_name.to_owned()));
                }
                continue;
            }
            if seen.insert(folded) {
                next.push(value.clone());
            }
            if means == Some(Means::Both) && !named && seen.insert(target.clone()) {
                changed += 1;
                next.push(Value::String(self.target_name.to_owned()));
            }
        }
        if changed > 0 {
            record.insert("active_entities".to_owned(), Value::Array(next));
        }
        changed
    }
}
