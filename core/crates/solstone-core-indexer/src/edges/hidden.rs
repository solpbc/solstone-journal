// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner has hidden, as names might mean it.
//!
//! Connections match names against visible entities alone. Without this, what
//! was said of a hidden "Sam Rivera" would be counted for a visible "Sam".

use std::path::Path;

use serde_json::Value;
use solstone_core_entity::hidden_names::{
    HIDE_DETACHED_BY, HiddenName, HiddenNames, HideUndecidable, read_hidden_names,
    read_identity_strict,
};
use solstone_core_entity_matching::{
    EntityNameCandidate, EntityNameMatchOutcome, MatchTier, NameMatcher, NameOf,
    PoliteCandidateMeta, name_spelling_key, polite_base_normalized,
};

use super::EdgeError;
use super::candidates::{
    FacetLink, JournalEntities, candidate_and_meta_from_entity, candidates_digest_text,
    enrich_relationship_with_journal, json_truthy, polite_meta_digest_text,
};

/// How far `found` is from the `name` it was found by, nearest first. The name
/// in any letter case, an alias, an honorific form and an email are all as near
/// as a match gets. A first name says the least about a name of several words.
pub(super) fn distance(tier: MatchTier, name: &str, found: &EntityNameCandidate) -> u8 {
    match tier {
        // An id of one word is spelled like a name, and stays after a rename.
        MatchTier::Exact | MatchTier::CaseInsensitive if !goes_by(found, name) => {
            MatchTier::Slug as u8
        }
        MatchTier::Exact | MatchTier::CaseInsensitive | MatchTier::Email => 0,
        MatchTier::FirstWord if name.split_whitespace().nth(1).is_some() => u8::MAX,
        tier => tier as u8,
    }
}

/// Whether `name` is a name or alias of `entity`, or an honorific form of one,
/// with or without its accents.
fn goes_by(entity: &EntityNameCandidate, name: &str) -> bool {
    let name = spelling(name);
    spelling(&entity.name) == name || entity.aka.iter().any(|aka| spelling(aka) == name)
}

/// What the spellings of one name share: its honorific forms, in any letter
/// case, with or without its accents.
pub(super) fn spelling(name: &str) -> String {
    polite_base_normalized(&name_spelling_key(name)).to_owned()
}

/// Hidden entities, and names hidden without one, which have no id. Each has a
/// matcher of its own, so two who go by one name don't rule each other out.
#[derive(Default)]
pub(super) struct Hidden(Vec<(EntityNameCandidate, PoliteCandidateMeta, NameMatcher)>);

impl Hidden {
    /// Everything hidden in the journal. An entity whose file can't be read
    /// can't say that it's hidden, so it isn't counted.
    pub(super) fn in_journal((entities, _): &JournalEntities) -> Self {
        let mut hidden = Self::default();
        for entity in entities.values() {
            if json_truthy(entity.get("blocked")) {
                hidden.add(candidate_and_meta_from_entity(entity));
            }
        }
        hidden
    }

    /// What `facet`, with these `links`, keeps hidden, by the rule
    /// `facet_hidden_keys` has for them, except that only a link a hide marked
    /// leaves it undecided when its entity can't be read.
    pub(super) fn in_facet(
        journal: &Path,
        facet: &str,
        links: &[FacetLink],
        (entities, dirs_by_id): &JournalEntities,
    ) -> Result<Self, EdgeError> {
        let undecidable = |cause: HideUndecidable| EdgeError::HiddenNames(cause.to_string());
        let mut hidden = Self::default();
        for (folder, link, written_id) in links {
            let id = written_id.as_ref().unwrap_or(folder);
            let mut dir = dirs_by_id.get(id).unwrap_or(folder);
            let saved = entities.get(dir);
            let marked = json_truthy(link.get("detached"))
                && link.get("detached_by").and_then(Value::as_str) == Some(HIDE_DETACHED_BY);
            let mut fields = [Some(link), saved].into_iter().flatten();
            if !marked && !fields.any(|fields| json_truthy(fields.get("blocked"))) {
                continue;
            }
            if marked && saved.is_none() {
                // Its id stands in for an entity that's gone, but not for one
                // that is there and can't be read.
                read_identity_strict(journal, id).map_err(undecidable)?;
                dir = id;
            }
            let mut link = link.clone();
            link.insert("entity_id".to_owned(), Value::String(dir.clone()));
            let mut entity = enrich_relationship_with_journal(link, saved);
            let name = entity.get("name").and_then(Value::as_str);
            if name.is_none_or(str::is_empty) {
                entity.insert("name".to_owned(), Value::String(dir.clone()));
            }
            hidden.add(candidate_and_meta_from_entity(&entity));
        }
        let names = match read_hidden_names(journal, facet) {
            HiddenNames::Absent => Vec::new(),
            HiddenNames::Present(names) => names,
            HiddenNames::Damaged { path, detail } => {
                return Err(undecidable(HideUndecidable::HiddenNames { path, detail }));
            }
        };
        for HiddenName { name, .. } in names {
            // One word could be anybody's first name.
            if name.split_whitespace().nth(1).is_some() {
                let candidate = EntityNameCandidate {
                    id: None,
                    name,
                    aka: Vec::new(),
                    emails: Vec::new(),
                };
                hidden.add(Some((candidate, PoliteCandidateMeta::person(false))));
            }
        }
        Ok(hidden)
    }

    fn add(&mut self, entity: Option<(EntityNameCandidate, PoliteCandidateMeta)>) {
        if let Some((candidate, meta)) = entity {
            let matcher =
                NameMatcher::with_polite_guards(std::slice::from_ref(&candidate), &[meta]);
            self.0.push((candidate, meta, matcher));
        }
    }

    /// Whether anything hidden is nearer to `name` than a match `than` from it.
    pub(super) fn is_nearer(&self, name: &str, asked: NameOf, than: u8) -> bool {
        self.0.iter().any(|(candidate, meta, matcher)| {
            // Nothing says what a name without an entity is of.
            let asked = match candidate.id {
                None => NameOf::UNKNOWN,
                Some(_) if asked == NameOf::PERSON && !meta.is_person => return false,
                Some(_) => asked,
            };
            match matcher.find_detailed_for(name, 90.0, asked) {
                EntityNameMatchOutcome::Matched { tier, .. }
                | EntityNameMatchOutcome::Ambiguous { tier, .. } => {
                    distance(tier, name, candidate) < than
                }
                EntityNameMatchOutcome::NoMatch => false,
            }
        })
    }

    /// What a saved digest adds for this: nothing when nothing is hidden.
    pub(super) fn digest_text(&self) -> String {
        let each = self.0.iter().map(|(candidate, meta, _)| {
            let name = candidates_digest_text(std::slice::from_ref(candidate));
            format!("|hidden:{name}{}", polite_meta_digest_text(&[*meta]))
        });
        each.collect()
    }
}
