// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which Glow words would show someone or something the owner keeps out of
//! sight. The nightly that picks the words and the endpoint that shows them both
//! ask here, whatever kind of word it is.

use std::collections::BTreeSet;

use solstone_core_entity_matching::normalize_resolution_query;
use solstone_core_format::unspaced::{Script, script};
use unicode_normalization::char::is_combining_mark;

use super::hidden_names::HiddenKeys;
use super::journal_entities::{JournalEntity, entity_type_is_person, identity_names};

/// The names a Glow word may not be, or have in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrivateWords {
    /// Every private name, whatever it is of.
    names: BTreeSet<String>,
    /// First names of blocked and hidden people, where one says who is meant.
    first_names: BTreeSet<String>,
    /// What a blocked or hidden person can be called, and what the owner hid by
    /// name, which may be a person.
    people: BTreeSet<String>,
    owner: BTreeSet<String>,
    /// What the people who are shown can be called.
    shown_people: BTreeSet<String>,
}

impl PrivateWords {
    /// The private names among `entities` and what the facets keep hidden.
    /// `owner_id` is the entity the owner's settings name, or empty.
    pub fn of_entities(
        hidden: &[HiddenKeys],
        entities: &[(String, JournalEntity)],
        owner_id: &str,
    ) -> Self {
        let mut private = Self::default();
        for facet in hidden {
            for name in facet.owner_names() {
                add_name_and_first(&mut private.people, name);
                private.add_names([name.as_str()]);
            }
            for entity in facet.entities() {
                private.add_entity([entity.name.as_str()], entity.is_person());
            }
        }
        for (folder, entity) in entities {
            let names = || identity_names(&entity.value);
            let is_person = entity_type_is_person(entity.entity_type());
            if entity.is_principal() || (!owner_id.is_empty() && entity.id == owner_id) {
                private.add_owner(names());
            } else if entity.is_blocked() || is_hidden(hidden, folder, entity) {
                private.add_entity(names(), is_person);
            } else if is_person {
                for name in names() {
                    add_name_and_first(&mut private.shown_people, name);
                }
            }
        }
        private
    }

    /// Add names the owner goes by.
    pub fn add_owner<'a>(&mut self, names: impl IntoIterator<Item = &'a str>) {
        for name in names {
            add_name_and_first(&mut self.owner, name);
        }
    }

    /// Add names of things and places, such as one the owner hid.
    pub fn add_names<'a>(&mut self, names: impl IntoIterator<Item = &'a str>) {
        self.names.extend(names.into_iter().filter_map(key));
    }

    fn add_entity<'a>(&mut self, names: impl IntoIterator<Item = &'a str>, is_person: bool) {
        for name in names {
            self.add_names([name]);
            if is_person {
                add_name_and_first(&mut self.people, name);
                self.first_names
                    .extend(first_word(name).filter(|first| says_who(first)));
            }
        }
    }

    /// Whether a word for a person is a private name, or the first of one. Someone
    /// who is shown may have the name of a hidden place.
    pub fn refuses_person(&self, word: &str) -> bool {
        let word = normalize_resolution_query(word);
        self.owner.contains(&word)
            || self.people.contains(&word)
            || self.names.contains(&word) && !self.shown_people.contains(&word)
    }

    /// Whether a word for a place is a private name or has one in it. A first
    /// name isn't enough: many are also a town's.
    pub fn refuses_place(&self, word: &str) -> bool {
        let word = normalize_resolution_query(word);
        self.owner.contains(&word) || self.names.iter().any(|name| has_name(&word, name))
    }

    /// Whether any other word is a private name or a first name, or has one in it.
    pub fn refuses_thing(&self, word: &str) -> bool {
        let word = normalize_resolution_query(word);
        self.owner.contains(&word)
            || (self.names.iter().chain(&self.first_names)).any(|name| has_name(&word, name))
    }
}

/// Whether a facet keeps this saved entity hidden, by its id or any of its names.
pub fn is_hidden(hidden: &[HiddenKeys], folder: &str, entity: &JournalEntity) -> bool {
    let kind = entity.entity_type();
    hidden.iter().any(|facet| {
        facet.hides_saved(&entity.id, folder, kind)
            || identity_names(&entity.value).any(|name| facet.is_hidden_typed(name, kind))
    })
}

fn key(name: &str) -> Option<String> {
    Some(normalize_resolution_query(name)).filter(|name| !name.is_empty())
}

fn first_word(name: &str) -> Option<String> {
    let name = normalize_resolution_query(name);
    let (first, _) = name.split_once(' ')?;
    Some(first.to_owned())
}

fn add_name_and_first(names: &mut BTreeSet<String>, name: &str) {
    names.extend(key(name).into_iter().chain(first_word(name)));
}

/// Whether a first name is long enough to say who is meant, and isn't a title or
/// an initial.
fn says_who(first: &str) -> bool {
    let whole_words = |c| matches!(script(c), Some(Script::Han | Script::Hangul));
    let enough = if first.chars().any(whole_words) { 2 } else { 3 };
    letters(first) >= enough && !first.ends_with('.')
}

fn letters(name: &str) -> usize {
    name.chars().filter(|c| c.is_alphabetic()).count()
}

/// Whether `word` is `name`, or has it as a word of its own. Both are normalized.
fn has_name(word: &str, name: &str) -> bool {
    let (Some(first), Some(last)) = (name.chars().next(), name.chars().next_back()) else {
        return false;
    };
    word.match_indices(name).any(|(at, _)| {
        let before = word[..at].chars().next_back();
        let after = word[at + name.len()..].chars().next();
        let starts = before.is_none_or(|before| parts(before, first));
        let ends = after.is_none_or(|after| parts(last, after));
        // Without spaces nothing shows where a word ends, so there a name counts
        // by its length: a short one is often part of an ordinary word.
        let joined = |edge: Option<char>, of_name: char| {
            edge.is_some_and(|edge| is_unspaced(edge) && is_unspaced(of_name))
        };
        let long = letters(name) >= if name.chars().any(is_han) { 2 } else { 4 };
        // Korean joins its endings to a name.
        let korean = is_hangul(last) && letters(name) >= 2;
        (starts || long && joined(before, first))
            && (ends || long && joined(after, last) || korean && after.is_some_and(is_hangul))
            && !after.is_some_and(is_combining_mark)
    })
}

/// Whether two neighbours belong to different words.
fn parts(before: char, after: char) -> bool {
    let in_word = |c: char| c.is_alphanumeric() || is_combining_mark(c);
    !in_word(before)
        || !in_word(after)
        || is_hangul(before) != is_hangul(after)
        || is_unspaced(before) != is_unspaced(after)
}

fn is_unspaced(c: char) -> bool {
    script(c).is_some_and(|script| script != Script::Hangul)
}

fn is_han(c: char) -> bool {
    script(c) == Some(Script::Han)
}

fn is_hangul(c: char) -> bool {
    script(c) == Some(Script::Hangul)
}

#[cfg(test)]
mod tests {
    use super::super::hidden_names::{
        HiddenName, encode_hidden_names, facet_hidden_keys, hidden_names_rel,
    };
    use super::*;
    use serde_json::json;

    /// The names of blocked people and things, and of people who are shown.
    fn private(people: &[&str], things: &[&str], shown: &[&str]) -> PrivateWords {
        let entity = |name: &&str, kind: &str, blocked: bool| {
            let id = format!("{kind}-{name}");
            let value = json!({"id": id, "name": name, "type": kind, "blocked": blocked});
            (id.clone(), JournalEntity { id, value })
        };
        let entities: Vec<_> = (people.iter().map(|name| entity(name, "Person", true)))
            .chain(things.iter().map(|name| entity(name, "Company", true)))
            .chain(shown.iter().map(|name| entity(name, "Person", false)))
            .collect();
        PrivateWords::of_entities(&[], &entities, "")
    }

    #[test]
    fn a_thing_with_a_private_name_in_it_is_refused() {
        for (name, refused, kept) in [
            (
                "Bob Smith",
                &["bob smith", "bob", "bob dinner", "bob's boat", "bobと夕食"][..],
                &["bobsled", "smith", "boat"][..],
            ),
            ("José", &["jose\u{301}", "josé's bike"], &["jose"]),
            ("田中", &["田中", "田中と夕食"], &["田んぼ"]),
            ("林", &["林", "林 宅"], &["森林浴"]),
            ("田中 太郎", &["田中と夕食"], &["太郎"]),
            ("지민", &["지민", "지민과 산책"], &["김지민"]),
            ("김 지민", &["김 지민"], &["김밥", "산책"]),
            ("นา", &["นา", "นา วันเกิด"], &["สนาม"]),
            ("สมชาย", &["ไปหาสมชายกัน"], &["ชาย"]),
            ("さくら", &["さくら"], &["さくら祭り"]),
            ("రవి", &["రవి", "రవి పెళ్లి"], &["రవికిరణ్"]),
            ("Dr. Lee", &["dr. lee"], &["dr. visit"]),
            ("Al Green", &["al green"], &["al fresco"]),
        ] {
            let private = private(&[name], &[], &[]);
            for word in refused {
                assert!(private.refuses_thing(word), "{name}: {word}");
            }
            for word in kept {
                assert!(!private.refuses_thing(word), "{name}: {word}");
            }
        }
    }

    #[test]
    fn only_a_persons_first_name_counts() {
        let private = private(&["Austin Lee"], &["Coffee Bean", "Acme"], &[]);
        for word in ["coffee bean", "acme picnic", "austin", "austin trip"] {
            assert!(private.refuses_thing(word), "{word}");
        }
        for word in ["coffee", "bean soup", "acmes"] {
            assert!(!private.refuses_thing(word), "{word}");
        }
        assert!(!private.refuses_place("austin"));
        for word in ["austin lee", "acme", "acme tower"] {
            assert!(private.refuses_place(word), "{word}");
        }
    }

    #[test]
    fn a_person_is_refused_by_their_whole_name_or_its_first_word() {
        let mut private = private(&["Bob Smith", "Li Wei"], &["Rowan"], &["Bob Lee", "Ana"]);
        private.add_names(["Jordan", "Ana"]);
        for word in ["bob smith", "bob", "li", "rowan", "jordan"] {
            assert!(private.refuses_person(word), "{word}");
        }
        for word in ["bob lee", "smith", "ana"] {
            assert!(!private.refuses_person(word), "{word}");
        }
    }

    #[test]
    fn the_owner_is_no_word_of_any_kind() {
        let mut private = PrivateWords::default();
        private.add_owner(["Robin Vale"]);
        for word in ["robin", "robin vale"] {
            assert!(private.refuses_person(word), "{word}");
            assert!(private.refuses_place(word), "{word}");
            assert!(private.refuses_thing(word), "{word}");
        }
        assert!(!private.refuses_thing("robin nest"));
    }

    #[test]
    fn a_name_the_owner_hid_leaves_its_first_word_to_things() {
        let journal = tempfile::tempdir().unwrap();
        let names = ["Coffee Bean", "Morning Brew"].map(|name| HiddenName {
            name: name.to_owned(),
            hidden_at: "2026-10-01T00:00:00Z".to_owned(),
        });
        solstone_core_journal_io::atomic_replace(
            journal.path().join(hidden_names_rel("personal")),
            &encode_hidden_names(&names),
            solstone_core_journal_io::AtomicWriteOptions::default(),
        )
        .unwrap();
        let hidden = facet_hidden_keys(journal.path(), "personal").unwrap();
        let private = PrivateWords::of_entities(&[hidden], &[], "");
        for word in ["coffee", "morning walk"] {
            assert!(!private.refuses_thing(word), "{word}");
        }
        assert!(private.refuses_thing("coffee bean"));
        assert!(private.refuses_thing("coffee bean run"));
        assert!(private.refuses_person("morning"));
    }
}
