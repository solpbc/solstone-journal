// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::tz::TimeZone;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use solstone_core_entity::hidden_names::facet_hidden_keys;
use solstone_core_entity_matching::{
    ConfidentMatcher, EntityNameCandidate, EntityNameMatchOutcome, NameMatcher, NameOf,
    PoliteCandidateMeta, PoliteGuards, normalize_resolution_query,
};

use crate::edges::former::FormerNames;
use crate::edges::hidden::{Hidden, distance, spelling};
use crate::edges::speaker::SpeakerEntityIndex;
use crate::edges::{EdgeContext, EdgeError};

type JsonObject = Map<String, Value>;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EdgeDropCounter {
    drops: usize,
}

impl EdgeDropCounter {
    pub fn reset(&mut self) {
        self.drops = 0;
    }

    pub fn record_drop(&mut self) {
        self.drops += 1;
    }

    pub fn drops(&self) -> usize {
        self.drops
    }
}

/// How a name lookup resolves against entities. Stored in `edge_lookups.confident`
/// so invalidation re-checks each file with the same rules extraction used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LookupMode {
    /// Standard fuzzy entity matching for a name nothing says the kind of
    /// (`EdgeResolver::resolve`).
    Standard,
    /// High-confidence match of someone taking part: exact name, email, or entity id
    /// (`EdgeResolver::resolve_confident`).
    Confident,
    /// Messaging sender resolution (`EdgeResolver::resolve_messaging_sender`): owner self-pronouns
    /// map exclusively to the unique live admissible principal; other names match as `Person`.
    MessagingSender,
    /// Standard fuzzy entity matching for a known non-`Person` mention
    /// (`EdgeResolver::resolve_typed`): Layer A polite matching is disabled
    /// and 4+ char cross-type polite fuzzy/prefix pairs are vetoed.
    StandardNonPolite,
    /// Standard fuzzy matching of a person's name, which no place answers to
    /// (`EdgeResolver::resolve_typed`).
    Person,
    /// Standard fuzzy matching of a place's name, which no person answers to
    /// (`EdgeResolver::resolve_typed`).
    Place,
    /// The stored id of someone, never a place's (`EdgeResolver::someone`).
    SomeoneId,
    /// The stored id something is related to, which may be anyone's
    /// (`EdgeResolver::related_to`).
    RelatedId,
    /// The same, where the relation is one only a thing can have.
    RelatedThingId,
}

impl LookupMode {
    /// What the looked-up name was said of.
    fn asked(self) -> NameOf {
        match self {
            Self::Standard => NameOf::UNKNOWN,
            Self::Confident | Self::MessagingSender | Self::Person => NameOf::PERSON,
            Self::StandardNonPolite => NameOf::THING,
            Self::Place => NameOf::PLACE,
            Self::SomeoneId | Self::RelatedId | Self::RelatedThingId => NameOf::UNKNOWN,
        }
    }

    pub fn to_sql(self) -> i64 {
        match self {
            Self::Standard => 0,
            Self::Confident => 1,
            Self::MessagingSender => 2,
            Self::StandardNonPolite => 3,
            Self::Person => 4,
            Self::Place => 5,
            Self::SomeoneId => 6,
            Self::RelatedId => 7,
            Self::RelatedThingId => 8,
        }
    }

    pub fn from_sql(value: i64) -> Self {
        match value {
            1 => Self::Confident,
            2 => Self::MessagingSender,
            3 => Self::StandardNonPolite,
            4 => Self::Person,
            5 => Self::Place,
            6 => Self::SomeoneId,
            7 => Self::RelatedId,
            8 => Self::RelatedThingId,
            _ => Self::Standard,
        }
    }
}

/// Whether `name` is an owner self-reference pronoun as written by messaging UI
/// chrome ("Me", "You", etc.). Kept strictly to the closed owner-self set so
/// messaging sender resolution never steals third-party names.
pub fn is_owner_self_pronoun(name: &str) -> bool {
    matches!(
        name.trim().to_lowercase().as_str(),
        "me" | "myself" | "i" | "you" | "yourself"
    )
}

/// One name a file asked the resolver about, and who it resolved to. An edge
/// file's rows depend on these answers as much as on its own bytes, so the
/// index keeps them to tell which files an entity change reaches.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgeLookup {
    pub facet: String,
    pub mode: LookupMode,
    pub name: String,
    pub entity_id: Option<String>,
}

pub struct EdgeResolver {
    journal: PathBuf,
    cache: BTreeMap<String, Vec<EntityNameCandidate>>,
    meta: BTreeMap<String, Vec<PoliteCandidateMeta>>,
    confident: BTreeMap<String, ConfidentMatcher>,
    matchers: BTreeMap<String, NameMatcher>,
    /// What each facet keeps hidden, or why that can't be told.
    hidden: BTreeMap<String, Result<Hidden, EdgeError>>,
    /// Who in each facet used to go by a name nobody goes by now. Only
    /// `match_name` reads it: an invite, or a name spelled a little otherwise,
    /// finds no one by a former name.
    former: BTreeMap<String, BTreeMap<String, String>>,
    /// The journal's former names, read once and shared by every facet.
    journal_former: Option<FormerNames>,
    /// The journal's entities, read once and shared by every facet.
    journal_entities: Option<JournalEntities>,
    /// Whole-journal Layer A polite guards (including blocked conflicting titles
    /// and configured owner names), built once from `journal_entities`.
    journal_polite_guards: Option<PoliteGuards>,
    /// Cached unique live admissible principal folder, read at most once.
    principal_dir: Option<Option<String>>,
    // A resolver reads the entities once, so a name resolves the same way for
    // its whole life: remember each answer instead of matching it again.
    answers: BTreeMap<(String, LookupMode, String), Option<String>>,
    file_lookups: BTreeSet<EdgeLookup>,
    drops: EdgeDropCounter,
    owner_timezone: Option<Result<TimeZone, EdgeError>>,
    speaker_entities: Option<SpeakerEntityIndex>,
}

impl EdgeResolver {
    pub fn new(journal: &Path) -> Self {
        Self {
            journal: journal.to_path_buf(),
            cache: BTreeMap::new(),
            meta: BTreeMap::new(),
            confident: BTreeMap::new(),
            matchers: BTreeMap::new(),
            hidden: BTreeMap::new(),
            former: BTreeMap::new(),
            journal_former: None,
            journal_entities: None,
            journal_polite_guards: None,
            principal_dir: None,
            answers: BTreeMap::new(),
            file_lookups: BTreeSet::new(),
            drops: EdgeDropCounter::default(),
            owner_timezone: None,
            speaker_entities: None,
        }
    }

    pub fn begin_file(&mut self) {
        self.drops.reset();
        self.file_lookups.clear();
    }

    /// The names the current file looked up since `begin_file`.
    pub fn take_lookups(&mut self) -> Vec<EdgeLookup> {
        std::mem::take(&mut self.file_lookups).into_iter().collect()
    }

    /// Resolve a recorded lookup again against the entities this resolver read.
    pub fn answer(
        &mut self,
        facet: &str,
        mode: LookupMode,
        name: &str,
    ) -> Result<Option<String>, EdgeError> {
        let context = EdgeContext {
            path: String::new(),
            day: String::new(),
            facet: facet.to_owned(),
        };
        let answer = match mode {
            LookupMode::SomeoneId | LookupMode::RelatedId | LookupMode::RelatedThingId => {
                self.stored_id(name, mode)
            }
            _ => self.resolve_with(&context, name, mode),
        };
        self.file_lookups.clear();
        answer
    }

    /// The someone that a stored `entity_id` and `name` stand for. That's the
    /// id, unless it's a place's: the owner may have made the entity a place
    /// since, and then only the name still says who it was.
    pub fn someone(
        &mut self,
        context: &EdgeContext,
        entity_id: &str,
        name: Option<&Value>,
    ) -> Result<Option<String>, EdgeError> {
        if let Some(id) = self.stored_id(entity_id, LookupMode::SomeoneId)? {
            return Ok(Some(id));
        }
        match name.and_then(Value::as_str) {
            Some(name) if !name.trim().is_empty() => self.resolve_confident(context, name),
            _ => Ok(None),
        }
    }

    /// The entity a relation of `kind` to the stored `entity_id` and `name` is
    /// with. Only a person can be a friend or a colleague. Otherwise a name can
    /// be written down before its entity is saved, as a company or a place, and
    /// then saved as the other of the two.
    pub fn related_to(
        &mut self,
        context: &EdgeContext,
        entity_id: &str,
        name: Option<&Value>,
        kind: &str,
    ) -> Result<Option<String>, EdgeError> {
        match kind {
            "works-with" | "reports-to" | "family-of" | "knows" => {
                self.someone(context, entity_id, name)
            }
            "works-at" | "uses" => self.stored_id(entity_id, LookupMode::RelatedThingId),
            _ => self.stored_id(entity_id, LookupMode::RelatedId),
        }
    }

    fn stored_id(
        &mut self,
        entity_id: &str,
        mode: LookupMode,
    ) -> Result<Option<String>, EdgeError> {
        let (entities, dirs_by_id) = self.ensure_journal_entities("")?;
        // Each live entity's type, by the id a record names it with.
        let type_of = |id: &str| {
            let dir = dirs_by_id.get(id).map_or(id, String::as_str);
            entities
                .get(dir)
                .map(|entity| entity.get("type").and_then(Value::as_str))
        };
        let answer = if mode == LookupMode::SomeoneId {
            let place = type_of(entity_id).is_some_and(solstone_core_entity::entity_type_is_place);
            (!place).then(|| entity_id.to_owned())
        } else {
            let was_place = solstone_core_entity::is_place_id(entity_id);
            let other = if was_place {
                solstone_core_entity::id_name_slug(entity_id).to_owned()
            } else {
                solstone_core_entity::entity_id_for(entity_id, Some("Place"))
            };
            let moved = type_of(entity_id).is_none()
                && (was_place || mode == LookupMode::RelatedThingId)
                && type_of(&other)
                    .is_some_and(|kind| !solstone_core_entity::entity_type_is_person(kind));
            Some(if moved { other } else { entity_id.to_owned() })
        };
        self.file_lookups.insert(EdgeLookup {
            facet: String::new(),
            mode,
            name: entity_id.to_owned(),
            entity_id: answer.clone(),
        });
        Ok(answer)
    }

    pub fn drops(&self) -> usize {
        self.drops.drops()
    }

    pub fn drops_mut(&mut self) -> &mut EdgeDropCounter {
        &mut self.drops
    }

    pub fn resolve(
        &mut self,
        context: &EdgeContext,
        name: &str,
    ) -> Result<Option<String>, EdgeError> {
        self.resolve_with(context, name, LookupMode::Standard)
    }

    /// Resolve the name of an entity detected with `entity_type`.
    pub fn resolve_typed(
        &mut self,
        context: &EdgeContext,
        name: &str,
        entity_type: Option<&str>,
    ) -> Result<Option<String>, EdgeError> {
        let mode = if solstone_core_entity::entity_type_is_person(entity_type) {
            LookupMode::Person
        } else if solstone_core_entity::entity_type_is_place(entity_type) {
            LookupMode::Place
        } else {
            LookupMode::StandardNonPolite
        };
        self.resolve_with(context, name, mode)
    }

    /// Resolve a name only to an entity it names with high confidence: as
    /// written, ignoring case, by email or by the entity's id. A looser match,
    /// such as a first name alone, resolves to no one.
    pub fn resolve_confident(
        &mut self,
        context: &EdgeContext,
        name: &str,
    ) -> Result<Option<String>, EdgeError> {
        self.resolve_with(context, name, LookupMode::Confident)
    }

    /// Resolve a messaging sender label: owner self-pronouns ("Me", "You", etc.)
    /// map exclusively to the journal's unique live admissible principal folder
    /// (never falling through to a literal entity named "Me"); all other sender
    /// names resolve with standard fuzzy matching.
    pub fn resolve_messaging_sender(
        &mut self,
        context: &EdgeContext,
        name: &str,
    ) -> Result<Option<String>, EdgeError> {
        self.resolve_with(context, name, LookupMode::MessagingSender)
    }

    fn resolve_with(
        &mut self,
        context: &EdgeContext,
        name: &str,
        mode: LookupMode,
    ) -> Result<Option<String>, EdgeError> {
        if name.trim().is_empty() {
            self.record_drop();
            return Ok(None);
        }
        let key = (context.facet.clone(), mode, name.to_owned());
        let answer = match self.answers.get(&key).cloned() {
            Some(answer) => answer,
            None => {
                let answer = self.match_name(context, name, mode)?;
                self.answers.insert(key, answer.clone());
                answer
            }
        };
        if answer.is_none() {
            self.record_drop();
        }
        self.file_lookups.insert(EdgeLookup {
            facet: context.facet.clone(),
            mode,
            name: name.to_owned(),
            entity_id: answer.clone(),
        });
        Ok(answer)
    }

    fn match_name(
        &mut self,
        context: &EdgeContext,
        name: &str,
        mode: LookupMode,
    ) -> Result<Option<String>, EdgeError> {
        if mode == LookupMode::MessagingSender && is_owner_self_pronoun(name) {
            return self.principal_dir();
        }
        self.load_facet(&context.facet)?;
        let outcome = match mode {
            // An id is never matched as a name: `stored_id` answers these.
            LookupMode::SomeoneId | LookupMode::RelatedId | LookupMode::RelatedThingId => None,
            LookupMode::Confident => {
                if !self.confident.contains_key(&context.facet) {
                    let guards = self.facet_polite_guards(&context.facet)?;
                    let candidates = self.cache.get(&context.facet).ok_or_else(|| {
                        EdgeError::Io(format!("candidate cache missing for {:?}", context.facet))
                    })?;
                    let meta = self.meta.get(&context.facet).ok_or_else(|| {
                        EdgeError::Io(format!("candidate meta missing for {:?}", context.facet))
                    })?;
                    self.confident.insert(
                        context.facet.clone(),
                        ConfidentMatcher::with_explicit_polite_guards(candidates, meta, guards),
                    );
                }
                let matcher = self
                    .confident
                    .get(&context.facet)
                    .expect("confident matcher inserted above");
                matcher.outcome_for(name, mode.asked())
            }
            LookupMode::Standard
            | LookupMode::MessagingSender
            | LookupMode::StandardNonPolite
            | LookupMode::Person
            | LookupMode::Place => {
                if !self.matchers.contains_key(&context.facet) {
                    let guards = self.facet_polite_guards(&context.facet)?;
                    let candidates = self.cache.get(&context.facet).ok_or_else(|| {
                        EdgeError::Io(format!("candidate cache missing for {:?}", context.facet))
                    })?;
                    let meta = self.meta.get(&context.facet).ok_or_else(|| {
                        EdgeError::Io(format!("candidate meta missing for {:?}", context.facet))
                    })?;
                    self.matchers.insert(
                        context.facet.clone(),
                        NameMatcher::with_explicit_polite_guards(candidates, meta, guards),
                    );
                }
                let matcher = self
                    .matchers
                    .get(&context.facet)
                    .expect("name matcher inserted above");
                Some(matcher.find_detailed_for(name, 90.0, mode.asked()))
            }
        };
        // Whoever goes by the name now, or has it as an email or an id, comes
        // first, and whoever used to go by it before anyone it's only like.
        let named = matches!(&outcome, Some(EntityNameMatchOutcome::Matched { tier, .. })
            if tier.is_high_confidence());
        let may_be_person = matches!(
            mode,
            LookupMode::Standard
                | LookupMode::Confident
                | LookupMode::MessagingSender
                | LookupMode::Person
        );
        if !named
            && may_be_person
            && let Some(former) = self.former.get(&context.facet)
            && let Some(folder) = former.get(&normalize_resolution_query(name))
        {
            return Ok(Some(folder.clone()));
        }
        let Some(EntityNameMatchOutcome::Matched {
            candidate_index,
            tier,
        }) = outcome
        else {
            return Ok(None);
        };
        let candidates = self.cache.get(&context.facet);
        let Some(found) = candidates.and_then(|candidates| candidates.get(candidate_index)) else {
            return Ok(None);
        };
        let (distance, asked) = (distance(tier, name, found), mode.asked());
        if distance > 0
            && self
                .hidden_in(&context.facet)?
                .is_nearer(name, asked, distance)
        {
            return Ok(None);
        }
        Ok(found.id.clone().filter(|entity_id| !entity_id.is_empty()))
    }

    fn hidden_in(&self, facet: &str) -> Result<&Hidden, EdgeError> {
        let hidden = self.hidden.get(facet).expect("its facet was just loaded");
        hidden.as_ref().map_err(Clone::clone)
    }

    /// The folder holding the journal's unique live, unblocked, non-placeholder
    /// `Person` principal, matching `solstone_core_entity::journal_principal_entry`.
    pub(crate) fn principal_dir(&mut self) -> Result<Option<String>, EdgeError> {
        if let Some(cached) = &self.principal_dir {
            return Ok(cached.clone());
        }
        let found = match solstone_core_entity::journal_principal_entry(&self.journal)
            .map_err(|error| EdgeError::Io(format!("principal lookup failed: {error}")))?
        {
            Some((dir, identity))
                if !identity
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(solstone_core_entity::is_placeholder_name) =>
            {
                Some(dir)
            }
            _ => None,
        };
        self.principal_dir = Some(found.clone());
        Ok(found)
    }

    /// A digest of the unique live admissible principal folder, so a principal
    /// grant, revocation, or ambiguity re-evaluates messaging owner-self lookups.
    pub fn principal_digest(&mut self) -> Result<i64, EdgeError> {
        Ok(digest_i64(self.principal_dir()?.unwrap_or_default()))
    }

    fn ensure_journal_entities(&mut self, facet: &str) -> Result<&JournalEntities, EdgeError> {
        if self.journal_entities.is_none() {
            let loaded = load_journal_entities(&self.journal).map_err(|error| {
                EdgeError::Io(format!(
                    "candidate load failed for facet {facet:?}: {error}"
                ))
            })?;
            self.journal_entities = Some(loaded);
        }
        Ok(self
            .journal_entities
            .as_ref()
            .expect("journal entities were just loaded"))
    }

    fn ensure_journal_polite_guards(&mut self, facet: &str) -> Result<PoliteGuards, EdgeError> {
        if let Some(guards) = &self.journal_polite_guards {
            return Ok(guards.clone());
        }
        let journal = self.journal.clone();
        let (entities, _) = self.ensure_journal_entities(facet)?;
        let guards = polite_guards_from_journal_map(&journal, entities);
        self.journal_polite_guards = Some(guards.clone());
        Ok(guards)
    }

    fn facet_polite_guards(&mut self, facet: &str) -> Result<PoliteGuards, EdgeError> {
        self.load_facet(facet)?;
        let mut guards = self.ensure_journal_polite_guards(facet)?;
        if let (Some(candidates), Some(meta)) = (self.cache.get(facet), self.meta.get(facet)) {
            guards.extend_from_candidates(candidates, meta);
        }
        Ok(guards)
    }

    fn load_facet(&mut self, facet: &str) -> Result<(), EdgeError> {
        if self.cache.contains_key(facet) {
            return Ok(());
        }
        let failed = |error: io::Error| {
            EdgeError::Io(format!(
                "candidate load failed for facet {facet:?}: {error}"
            ))
        };
        let journal = self.journal.clone();
        let entities = self.ensure_journal_entities(facet)?;
        let (hidden, (candidates, meta)) = if facet.is_empty() {
            let candidates = load_journal_candidates_with_meta(&journal).map_err(failed)?;
            (Ok(Hidden::in_journal(entities)), candidates)
        } else {
            let links = facet_links(&journal, facet).map_err(failed)?;
            let hidden = Hidden::in_facet(&journal, facet, &links, entities);
            (hidden, facet_candidates_with_meta(links, entities))
        };
        let former = self.former_in(facet, &candidates)?;
        self.former.insert(facet.to_owned(), former);
        self.hidden.insert(facet.to_owned(), hidden);
        self.cache.insert(facet.to_owned(), candidates);
        self.meta.insert(facet.to_owned(), meta);
        Ok(())
    }

    /// The names that `candidates`, who are `facet`'s, used to go by, but for
    /// those the facet hides or someone in it goes by. None when what it hides
    /// can't be read.
    fn former_in(
        &mut self,
        facet: &str,
        candidates: &[EntityNameCandidate],
    ) -> Result<BTreeMap<String, String>, EdgeError> {
        if self.journal_former.is_none() {
            let journal = self.journal.clone();
            let folders = sorted_child_dirs(&self.journal.join("entities"))
                .map_err(|error| EdgeError::Io(format!("former names load failed: {error}")))?;
            let folders = folders.into_iter().map(|(folder, _)| folder);
            let entities = self.ensure_journal_entities(facet)?;
            let former = FormerNames::read(&journal, folders, entities);
            self.journal_former = Some(former);
        }
        let former = self.journal_former.as_ref().expect("just read");
        let here: BTreeSet<&str> = candidates
            .iter()
            .filter_map(|one| one.id.as_deref())
            .collect();
        let mut names: BTreeMap<String, String> = (former.whose.iter())
            .filter(|(_, folder)| here.contains(folder.as_str()))
            .map(|(name, folder)| (name.clone(), folder.clone()))
            .collect();
        if names.is_empty() || facet.is_empty() {
            return Ok(names);
        }
        // A facet can hold an alias of its own for someone.
        let mut known_as: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        for one in candidates {
            for name in std::iter::once(&one.name).chain(&one.aka) {
                let whose = known_as.entry(spelling(name)).or_default();
                whose.insert(one.id.as_deref().unwrap_or_default());
            }
        }
        let hidden = match facet_hidden_keys(&self.journal, facet) {
            Ok(hidden) => hidden,
            Err(error) => {
                let former = self.journal_former.as_mut().expect("just read");
                former.unread.push(error.to_string());
                return Ok(BTreeMap::new());
            }
        };
        names.retain(|name, folder| {
            let mut whose = known_as.get(&spelling(name)).into_iter().flatten();
            whose.all(|one| *one == folder.as_str())
                && !hidden.is_hidden_typed(name, Some("Person"))
        });
        Ok(names)
    }

    /// What left some names out of the former ones since this was last asked:
    /// records that can't be read.
    pub fn take_unread_former_names(&mut self) -> Vec<String> {
        let former = self.journal_former.as_mut();
        former
            .map(|former| std::mem::take(&mut former.unread))
            .unwrap_or_default()
    }

    /// A digest of the entities `facet`'s names resolve against: equal digests
    /// resolve every name the same way.
    pub fn candidates_digest(&mut self, facet: &str) -> Result<i64, EdgeError> {
        self.load_facet(facet)?;
        let candidates = self.cache.get(facet).map(Vec::as_slice).unwrap_or_default();
        Ok(digest_i64(candidates_digest_text(candidates)))
    }

    /// A digest of the [`PoliteCandidateMeta`] (its kind, `is_principal`) for
    /// `facet`'s candidates together with whole-journal [`PoliteGuards`], paired
    /// with [`Self::candidates_digest`] in edge invalidation so entity `type`,
    /// `is_principal`, or cross-facet conflicting-title/colleague edits refresh
    /// affected edge lookups without altering existing `candidates_digest` markers.
    /// What the facet keeps hidden counts too, and what its people used to go
    /// by.
    pub fn polite_meta_digest(&mut self, facet: &str) -> Result<i64, EdgeError> {
        self.load_facet(facet)?;
        let guards = self.facet_polite_guards(facet)?;
        let meta = self.meta.get(facet).map(Vec::as_slice).unwrap_or_default();
        // Nothing when nobody was renamed, so that a saved digest still holds.
        let former: String = (self.former.get(facet).into_iter().flatten())
            .map(|(name, folder)| format!("|former:{name:?}={folder:?}"))
            .collect();
        Ok(digest_i64(format!(
            "{}|{}{}{former}",
            polite_meta_digest_text(meta),
            guards.digest_text(),
            self.hidden_in(facet)?.digest_text()
        )))
    }

    /// A digest of everything speaker labels resolve against.
    pub fn speakers_digest(&mut self) -> Result<i64, EdgeError> {
        let mut text = String::new();
        self.speaker_entities()?.describe(&mut text);
        Ok(digest_i64(text))
    }

    /// A digest of the owner's timezone, which places segment and event times.
    pub fn timezone_digest(&mut self) -> Result<i64, EdgeError> {
        Ok(digest_i64(
            self.owner_timezone()?
                .iana_name()
                .unwrap_or_default()
                .to_owned(),
        ))
    }

    pub fn record_drop(&mut self) {
        self.drops.record_drop();
    }

    pub fn preflight_owner_timezone(&mut self) -> Result<(), EdgeError> {
        self.owner_timezone().map(|_| ())
    }

    pub(super) fn owner_timezone(&mut self) -> Result<TimeZone, EdgeError> {
        if let Some(timezone) = &self.owner_timezone {
            return timezone.clone();
        }
        let timezone = super::owner_timezone_for_journal(&self.journal);
        self.owner_timezone = Some(timezone.clone());
        timezone
    }

    pub(super) fn speaker_entities(&mut self) -> Result<&SpeakerEntityIndex, EdgeError> {
        if self.speaker_entities.is_none() {
            let owner = self.principal_dir()?;
            let candidates = super::speaker::build_speaker_entity_index(&self.journal, owner)?;
            self.speaker_entities = Some(candidates);
        }
        match self.speaker_entities.as_ref() {
            Some(candidates) => Ok(candidates),
            None => Err(EdgeError::Io("speaker entity cache missing".to_string())),
        }
    }
}

/// The journal's unblocked entities, ready to match the people on an invite.
pub struct KnownPeople {
    candidates: Vec<EntityNameCandidate>,
    matcher: ConfidentMatcher,
    hidden: Hidden,
}

impl KnownPeople {
    pub fn load(journal: &Path) -> io::Result<Self> {
        let entities = load_journal_entities(journal)?;
        let guards = polite_guards_from_journal_map(journal, &entities.0);
        let (candidates, meta) = load_journal_candidates_with_meta(journal)?;
        let matcher = ConfidentMatcher::with_explicit_polite_guards(&candidates, &meta, guards);
        Ok(Self {
            candidates,
            matcher,
            hidden: Hidden::in_journal(&entities),
        })
    }

    pub fn new(candidates: Vec<EntityNameCandidate>) -> Self {
        let matcher = ConfidentMatcher::new(&candidates);
        Self {
            candidates,
            matcher,
            hidden: Hidden::default(),
        }
    }

    /// The known person an invitee is: by their email first, then by the name
    /// on the invite, each only with high confidence (as written, ignoring
    /// case, by email, or by the entity's id). A first name alone, or a name
    /// two people share, is no one. So is an email only hidden people have,
    /// whatever the name beside it.
    pub fn invitee(&self, name: Option<&str>, email: Option<&str>) -> Option<&EntityNameCandidate> {
        let email = email.map(str::trim).filter(|email| email.contains('@'));
        let name = name.map(str::trim).filter(|name| !name.is_empty());
        for text in [email, name].into_iter().flatten() {
            let (known, than) = match self.matcher.outcome_for(text, NameOf::PERSON) {
                Some(EntityNameMatchOutcome::Matched {
                    candidate_index,
                    tier,
                }) => {
                    let known = &self.candidates[candidate_index];
                    (Some(known), distance(tier, text, known))
                }
                Some(_) => continue,
                None => (None, 1),
            };
            if than > 0 && self.hidden.is_nearer(text, NameOf::PERSON, than) {
                return None;
            }
            if let Some(known) = known {
                return Some(known).filter(|known| known.id.is_some());
            }
        }
        None
    }
}

#[cfg(test)]
fn load_journal_candidates(journal: &Path) -> io::Result<Vec<EntityNameCandidate>> {
    Ok(load_journal_candidates_with_meta(journal)?.0)
}

fn load_journal_candidates_with_meta(
    journal: &Path,
) -> io::Result<(Vec<EntityNameCandidate>, Vec<PoliteCandidateMeta>)> {
    let mut candidates = Vec::new();
    let mut meta = Vec::new();
    for (entity_dir, mut entity) in journal_entities_by_folder(journal)? {
        entity.insert("id".to_string(), Value::String(entity_dir));
        if json_truthy(entity.get("blocked")) {
            continue;
        }
        if let Some((candidate, candidate_meta)) = candidate_and_meta_from_entity(&entity) {
            candidates.push(candidate);
            meta.push(candidate_meta);
        }
    }
    Ok((candidates, meta))
}

#[cfg(test)]
fn load_facet_candidates(journal: &Path, facet: &str) -> io::Result<Vec<EntityNameCandidate>> {
    let entities = load_journal_entities(journal)?;
    Ok(facet_candidates_with_meta(facet_links(journal, facet)?, &entities).0)
}

fn facet_candidates_with_meta(
    links: Vec<FacetLink>,
    (journal_entities, dirs_by_id): &JournalEntities,
) -> (Vec<EntityNameCandidate>, Vec<PoliteCandidateMeta>) {
    let mut candidates = Vec::new();
    let mut meta = Vec::new();
    for (linked_dir, relationship) in facet_link_per_entity(links, dirs_by_id) {
        let mut relationship = relationship;
        relationship.insert("entity_id".to_string(), Value::String(linked_dir.clone()));
        let enriched =
            enrich_relationship_with_journal(relationship, journal_entities.get(&linked_dir));
        if json_truthy(enriched.get("blocked")) {
            continue;
        }
        if let Some((candidate, candidate_meta)) = candidate_and_meta_from_entity(&enriched) {
            candidates.push(candidate);
            meta.push(candidate_meta);
        }
    }
    (candidates, meta)
}

fn polite_guards_from_journal_map(
    journal: &Path,
    entities: &BTreeMap<String, JsonObject>,
) -> PoliteGuards {
    let mut guards = PoliteGuards::new();
    for entity in entities.values() {
        if !solstone_core_entity::entity_type_is_person(entity.get("type").and_then(Value::as_str))
        {
            continue;
        }
        let name = string_field(entity.get("name")).unwrap_or_default();
        let aka = string_array(entity.get("aka"));
        if json_truthy(entity.get("blocked")) {
            guards.record_blocked_person_forms(
                std::iter::once(name.as_str()).chain(aka.iter().map(String::as_str)),
            );
        } else if !name.is_empty() && !solstone_core_entity::is_placeholder_name(&name) {
            guards.record_person_forms(
                json_truthy(entity.get("is_principal")),
                std::iter::once(name.as_str()).chain(aka.iter().map(String::as_str)),
            );
        }
    }
    let owner_names = solstone_core_entity::journal_identity_names(journal);
    guards.record_person_forms(
        true,
        owner_names.iter().map(|s| s.trim()).filter(|name| {
            !name.is_empty()
                && !solstone_core_entity::is_placeholder_name(name)
                && !solstone_core_entity::is_non_entity_person_label(name)
        }),
    );
    guards
}

pub(super) type JournalEntities = (BTreeMap<String, JsonObject>, BTreeMap<String, String>);

/// Journal entities by directory, and each effective id's directory, as the
/// entity store's identity map resolves it.
fn load_journal_entities(journal: &Path) -> io::Result<JournalEntities> {
    let mut entities = BTreeMap::new();
    for (entity_dir, mut entity) in journal_entities_by_folder(journal)? {
        entity.insert("id".to_string(), Value::String(entity_dir.clone()));
        entities.insert(entity_dir, entity);
    }
    let dirs_by_id = identity_dirs_by_id(journal)?;
    Ok((entities, dirs_by_id))
}

/// Each effective entity id with the directory that holds it, as the entity
/// store's identity map resolves it; empty when there is no `entities/`.
pub(crate) fn identity_dirs_by_id(journal: &Path) -> io::Result<BTreeMap<String, String>> {
    if !journal.join("entities").is_dir() {
        return Ok(BTreeMap::new());
    }
    Ok(solstone_core_entity::read_identity_map(journal)
        .map_err(io::Error::other)?
        .resolved
        .into_iter()
        .collect())
}

/// Every readable journal entity, keyed by the directory edges key it on, in
/// directory order. An identity file that is missing, damaged or unreadable is
/// skipped, as the entity store's readers do.
pub(super) fn journal_entities_by_folder(journal: &Path) -> io::Result<Vec<(String, JsonObject)>> {
    let mut entities = Vec::new();
    for (entity_dir, _) in sorted_child_dirs(&journal.join("entities"))? {
        // A folder the store can't place inside the journal holds no entity.
        let placed = solstone_core_entity::entity_identity_path(journal, &entity_dir)
            .is_ok_and(|path| path.is_file());
        if !placed {
            continue;
        }
        if let Ok(Some(identity)) = solstone_core_entity::read_entity_identity(journal, &entity_dir)
            && let Value::Object(entity) = identity.value().clone()
        {
            entities.push((entity_dir, entity));
        }
    }
    Ok(entities)
}

/// The one of `links` that speaks for each entity, keyed by the journal
/// directory edges key the entity on, in folder order; an entity whose link
/// doesn't count is left out. A link names its entity by id and its folder
/// can differ (a merge moves links without renaming them), so a stored id is
/// resolved through `dirs_by_id`, falling back to the folder name. The
/// entity's own folder speaks for it, detached or not. Links left in other
/// folders count only when none of them is detached, and then only the
/// first: two would tie in a matcher and match nothing.
pub(crate) fn facet_link_per_entity(
    links: Vec<FacetLink>,
    dirs_by_id: &BTreeMap<String, String>,
) -> Vec<(String, JsonObject)> {
    let mut order = Vec::new();
    let mut groups = BTreeMap::<String, Vec<(String, JsonObject)>>::new();
    for (folder, relationship, written_id) in links {
        let linked_dir = written_id
            .and_then(|id| dirs_by_id.get(&id).cloned())
            .unwrap_or_else(|| folder.clone());
        if !groups.contains_key(&linked_dir) {
            order.push(linked_dir.clone());
        }
        groups
            .entry(linked_dir)
            .or_default()
            .push((folder, relationship));
    }
    let mut chosen = Vec::new();
    for linked_dir in order {
        let mut group = groups.remove(&linked_dir).expect("grouped above");
        let own = group.iter().position(|(folder, _)| *folder == linked_dir);
        let relationship = match own {
            Some(index) => group.swap_remove(index).1,
            None if group
                .iter()
                .any(|(_, relationship)| json_truthy(relationship.get("detached"))) =>
            {
                continue;
            }
            None => group.swap_remove(0).1,
        };
        if json_truthy(relationship.get("detached")) {
            continue;
        }
        chosen.push((linked_dir, relationship));
    }
    chosen
}

/// A link's folder, its fields, and the entity id it stores, when it stores one.
pub(crate) type FacetLink = (String, JsonObject, Option<String>);

/// Every readable link of `facet`, in folder order. A link that is missing,
/// damaged or not a plain file is skipped.
pub(crate) fn facet_links(journal: &Path, facet: &str) -> io::Result<Vec<FacetLink>> {
    let dirs = solstone_core_entity::facet_links::LinkDirs::for_facet(journal, facet);
    let mut links = Vec::new();
    // A link folder the store can't place inside the journal holds nothing.
    let Ok(folders) = dirs.all_folders() else {
        return Ok(Vec::new());
    };
    for folder in folders {
        // A link that is dangling, or not a plain file, is not read.
        if !dirs.link_path(&folder).is_ok_and(|path| path.is_file()) {
            continue;
        }
        let Ok(Some(link)) = dirs.read_link(&folder) else {
            continue;
        };
        let Value::Object(fields) = link.value else {
            continue;
        };
        links.push((folder, fields, link.id_written.then_some(link.entity_id)));
    }
    Ok(links)
}

pub(super) fn enrich_relationship_with_journal(
    mut relationship: JsonObject,
    journal_entity: Option<&JsonObject>,
) -> JsonObject {
    let relationship_entity_id = string_field(relationship.get("entity_id")).unwrap_or_default();
    if let Some(journal_entity) = journal_entity {
        let id = journal_entity
            .get("id")
            .cloned()
            .unwrap_or(Value::String(relationship_entity_id));
        relationship.insert("id".to_string(), id);
        let name = journal_entity
            .get("name")
            .cloned()
            .unwrap_or_else(|| Value::String(String::new()));
        relationship.insert("name".to_string(), name);
        let entity_type = journal_entity
            .get("type")
            .cloned()
            .unwrap_or_else(|| Value::String(String::new()));
        relationship.insert("type".to_string(), entity_type);
        if json_truthy(journal_entity.get("aka"))
            && let Some(value) = journal_entity.get("aka")
        {
            relationship.insert("aka".to_string(), value.clone());
        }
        if json_truthy(journal_entity.get("is_principal")) {
            relationship.insert("is_principal".to_string(), Value::Bool(true));
        }
        if json_truthy(journal_entity.get("blocked")) {
            relationship.insert("blocked".to_string(), Value::Bool(true));
        }
    } else {
        relationship.insert("id".to_string(), Value::String(relationship_entity_id));
    }
    relationship.remove("entity_id");
    relationship
}

pub(super) fn candidate_and_meta_from_entity(
    entity: &JsonObject,
) -> Option<(EntityNameCandidate, PoliteCandidateMeta)> {
    let name = string_field(entity.get("name"))?;
    if name.is_empty() {
        return None;
    }
    let id = string_field(entity.get("id")).filter(|value| !value.is_empty());
    let is_principal = json_truthy(entity.get("is_principal"));
    Some((
        EntityNameCandidate {
            id,
            name,
            aka: string_array(entity.get("aka")),
            emails: string_array(entity.get("emails")),
        },
        PoliteCandidateMeta::typed(entity.get("type").and_then(Value::as_str), is_principal),
    ))
}

fn sorted_child_dirs(root: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    if !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            format!("{} is not a directory", root.display()),
        ));
    }
    let mut dirs = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        dirs.push((
            entry.file_name().to_string_lossy().into_owned(),
            entry.path(),
        ));
    }
    dirs.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(dirs)
}

fn string_field(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(text)) => Some(text.clone()),
        _ => None,
    }
}

fn string_array(value: Option<&Value>) -> Vec<String> {
    let Some(Value::Array(items)) = value else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| match item {
            Value::String(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn json_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_f64() != Some(0.0),
        Some(Value::String(value)) => !value.is_empty(),
        Some(Value::Array(value)) => !value.is_empty(),
        Some(Value::Object(value)) => !value.is_empty(),
    }
}

/// The text [`CandidateResolver::candidates_digest`] hashes. The digest is saved
/// in each journal's index, so the layout and the field names are written out
/// here and do not follow the type: renaming the struct or a field cannot
/// change a saved digest. Only the values themselves use the standard quoting
/// of strings, optional strings and string lists.
pub(super) fn candidates_digest_text(candidates: &[EntityNameCandidate]) -> String {
    let rows = candidates
        .iter()
        .map(|candidate| {
            let EntityNameCandidate {
                id,
                name,
                aka,
                emails,
            } = candidate;
            format!(
                "EntityNameCandidate {{ id: {id:?}, name: {name:?}, aka: {aka:?}, emails: {emails:?} }}"
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("Some([{rows}])")
}

pub(super) fn polite_meta_digest_text(meta: &[PoliteCandidateMeta]) -> String {
    let mut text = String::with_capacity(meta.len() * 4 + 2);
    text.push('[');
    for (index, item) in meta.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push(match item {
            _ if item.is_person => 'P',
            _ if item.is_place => 'L',
            _ => 'O',
        });
        text.push(if item.is_principal { '1' } else { '0' });
    }
    text.push(']');
    text
}

fn digest_i64(text: String) -> i64 {
    let digest = Sha256::digest(text.as_bytes());
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&digest[..8]);
    i64::from_le_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::reserve_temp_path;

    /// This value is saved in owners' journals. If this test fails you have
    /// changed what every existing journal owes (each facet's names are
    /// resolved again): restore the old value, or make the change deliberately
    /// and say so in the changelog.
    #[test]
    fn golden_candidates_digest() {
        let candidates = vec![
            EntityNameCandidate {
                id: Some("ada_lovelace".to_owned()),
                name: "Ada \"the countess\" O'Lovelace".to_owned(),
                aka: vec!["Ada".to_owned(), "A. L.".to_owned()],
                emails: vec!["ada@example.com".to_owned()],
            },
            EntityNameCandidate {
                id: None,
                name: "Zo\u{eb}".to_owned(),
                aka: Vec::new(),
                emails: Vec::new(),
            },
        ];
        assert_eq!(candidates_digest_text(&[]), "Some([])");
        assert_eq!(
            candidates_digest_text(&candidates),
            "Some([EntityNameCandidate { id: Some(\"ada_lovelace\"), name: \"Ada \\\"the countess\\\" O'Lovelace\", aka: [\"Ada\", \"A. L.\"], emails: [\"ada@example.com\"] }, EntityNameCandidate { id: None, name: \"Zo\u{eb}\", aka: [], emails: [] }])"
        );
        assert_eq!(
            digest_i64(candidates_digest_text(&candidates)),
            9130257801521164861
        );
    }
    use serde_json::json;
    use solstone_core_entity_matching::find_matching_entity;

    fn temp_root(name: &str) -> PathBuf {
        reserve_temp_path(&format!("solstone-core-indexer-edge-candidates-{name}"))
    }

    fn write_json(root: &Path, rel: &str, value: Value) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("test path should have parent"))
            .expect("create parent");
        fs::write(path, serde_json::to_string(&value).expect("encode json")).expect("write json");
    }

    #[test]
    fn facet_enrichment_preserves_relationship_aka_when_journal_aka_falsey() {
        let root = temp_root("relationship-aka");
        write_json(
            &root,
            "entities/alice/entity.json",
            json!({"name":"Alice Example","type":"Person","aka":[]}),
        );
        write_json(
            &root,
            "facets/work/entities/alice/entity.json",
            json!({"aka":["Work Alice"],"emails":["rel@example.com"]}),
        );

        let candidates = load_facet_candidates(&root, "work").expect("load facet candidates");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].id.as_deref(), Some("alice"));
        assert_eq!(candidates[0].name, "Alice Example");
        assert_eq!(candidates[0].aka, vec!["Work Alice"]);
        assert_eq!(candidates[0].emails, vec!["rel@example.com"]);
        fs::remove_dir_all(root).expect("cleanup relationship aka root");
    }

    #[test]
    fn facet_enrichment_truthy_journal_fields_override_or_skip() {
        let root = temp_root("truthy");
        write_json(
            &root,
            "entities/alice/entity.json",
            json!({"name":"Alice Example","type":"Person","aka":["Journal Alice"]}),
        );
        write_json(
            &root,
            "entities/blocked/entity.json",
            json!({"name":"Blocked Person","type":"Person","blocked":true}),
        );
        write_json(
            &root,
            "facets/work/entities/alice/entity.json",
            json!({"aka":["Work Alice"],"emails":["rel@example.com"]}),
        );
        write_json(
            &root,
            "facets/work/entities/blocked/entity.json",
            json!({"aka":["Blocked Work"]}),
        );
        write_json(
            &root,
            "facets/work/entities/detached/entity.json",
            json!({"name":"Detached","detached":true}),
        );

        let candidates = load_facet_candidates(&root, "work").expect("load facet candidates");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].aka, vec!["Journal Alice"]);
        fs::remove_dir_all(root).expect("cleanup truthy root");
    }

    #[test]
    fn enrichment_truthy_booleans_canonicalize_to_true() {
        let relationship = json!({"entity_id":"alice","is_principal":"relationship"});
        let journal_entity = json!({"id":"alice","name":"Alice Example","type":"Person","is_principal":"yes","blocked":"yes"});
        let enriched = enrich_relationship_with_journal(
            relationship
                .as_object()
                .expect("relationship object")
                .clone(),
            Some(journal_entity.as_object().expect("journal object")),
        );

        assert_eq!(enriched.get("is_principal"), Some(&Value::Bool(true)));
        assert_eq!(enriched.get("blocked"), Some(&Value::Bool(true)));
    }

    #[test]
    fn a_link_in_a_differently_named_folder_resolves_to_its_entity() {
        let root = temp_root("relinked");
        write_json(
            &root,
            "entities/solstone/entity.json",
            json!({"id":"solstone","name":"Solstone","type":"Project"}),
        );
        // After `sunstone` merged into `solstone`, the link kept its folder.
        write_json(
            &root,
            "facets/work/entities/sunstone/entity.json",
            json!({"entity_id":"solstone"}),
        );
        let candidates = load_facet_candidates(&root, "work").expect("load facet candidates");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].id.as_deref(), Some("solstone"));
        assert_eq!(candidates[0].name, "Solstone");
        fs::remove_dir_all(root).expect("cleanup relinked root");
    }

    #[test]
    fn two_links_to_one_entity_give_one_candidate() {
        let root = temp_root("duplicate-links");
        write_json(
            &root,
            "entities/jane_doe/entity.json",
            json!({"id":"jane_doe","name":"Jane Doe","type":"Person"}),
        );
        write_json(
            &root,
            "facets/work/entities/jane/entity.json",
            json!({"entity_id":"jane_doe"}),
        );
        write_json(
            &root,
            "facets/work/entities/jane_doe/entity.json",
            json!({"entity_id":"jane_doe"}),
        );
        let candidates = load_facet_candidates(&root, "work").expect("load facet candidates");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].id.as_deref(), Some("jane_doe"));
        assert!(find_matching_entity("Jane Doe", &candidates, 90.0).is_some());
        fs::remove_dir_all(root).expect("cleanup duplicate links root");
    }

    #[test]
    fn the_entitys_own_link_decides_over_a_link_left_in_another_folder() {
        let root = temp_root("own-link-decides");
        write_json(
            &root,
            "entities/beta/entity.json",
            json!({"id":"beta","name":"Beta Example","type":"Person"}),
        );
        write_json(
            &root,
            "facets/work/entities/alpha_old/entity.json",
            json!({"entity_id":"beta","aka":["Old Alpha"]}),
        );
        write_json(
            &root,
            "facets/work/entities/beta/entity.json",
            json!({"entity_id":"beta","detached":true}),
        );
        assert!(
            load_facet_candidates(&root, "work")
                .expect("load facet candidates")
                .is_empty()
        );
        write_json(
            &root,
            "facets/work/entities/beta/entity.json",
            json!({"entity_id":"beta","emails":["beta@example.com"]}),
        );
        let candidates = load_facet_candidates(&root, "work").expect("load facet candidates");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].emails, vec!["beta@example.com"]);
        assert!(candidates[0].aka.is_empty());
        fs::remove_dir_all(root).expect("cleanup own link root");
    }

    #[test]
    fn a_detached_leftover_link_keeps_an_entity_without_its_own_link_out() {
        let root = temp_root("detached-leftover");
        write_json(
            &root,
            "entities/beta/entity.json",
            json!({"id":"beta","name":"Beta Example","type":"Person"}),
        );
        write_json(
            &root,
            "facets/work/entities/a_old/entity.json",
            json!({"entity_id":"beta"}),
        );
        write_json(
            &root,
            "facets/work/entities/b_old/entity.json",
            json!({"entity_id":"beta","detached":true}),
        );
        assert!(
            load_facet_candidates(&root, "work")
                .expect("load facet candidates")
                .is_empty()
        );
        fs::remove_dir_all(root).expect("cleanup detached leftover root");
    }

    #[test]
    fn links_whose_folder_id_and_directory_agree_are_unchanged() {
        let root = temp_root("agreeing-links");
        write_json(
            &root,
            "entities/alice/entity.json",
            json!({"id":"alice","name":"Alice Example","type":"Person"}),
        );
        write_json(
            &root,
            "entities/bob/entity.json",
            json!({"name":"Bob Example","type":"Person"}),
        );
        write_json(
            &root,
            "facets/work/entities/alice/entity.json",
            json!({"entity_id":"alice","aka":["Al"]}),
        );
        write_json(&root, "facets/work/entities/bob/entity.json", json!({}));
        let candidates = load_facet_candidates(&root, "work").expect("load facet candidates");
        let ids: Vec<_> = candidates.iter().map(|c| c.id.as_deref()).collect();
        assert_eq!(ids, vec![Some("alice"), Some("bob")]);
        assert_eq!(candidates[0].aka, vec!["Al"]);
        fs::remove_dir_all(root).expect("cleanup agreeing links root");
    }

    #[cfg(unix)]
    #[test]
    fn an_identity_the_store_cannot_place_is_skipped() {
        let root = temp_root("dangling-identity");
        write_json(
            &root,
            "entities/ada/entity.json",
            json!({"name":"Ada Example"}),
        );
        fs::create_dir_all(root.join("entities/gone")).expect("dangling folder");
        std::os::unix::fs::symlink(
            root.join("nowhere.json"),
            root.join("entities/gone/entity.json"),
        )
        .expect("dangling identity");
        write_json(&root, "facets/work/entities/ada/entity.json", json!({}));

        let journal = load_journal_candidates(&root).expect("load journal candidates");
        assert_eq!(journal.len(), 1);
        let facet = load_facet_candidates(&root, "work").expect("load facet candidates");
        assert_eq!(facet.len(), 1);
        fs::remove_dir_all(root).expect("cleanup dangling root");
    }

    #[test]
    fn empty_facet_uses_journal_emails_but_facet_does_not_copy_them() {
        let root = temp_root("emails");
        write_json(
            &root,
            "entities/alice/entity.json",
            json!({"name":"Alice Example","type":"Person","emails":["journal@example.com"]}),
        );
        write_json(&root, "facets/work/entities/alice/entity.json", json!({}));

        let journal_candidates = load_journal_candidates(&root).expect("load journal candidates");
        assert_eq!(journal_candidates[0].emails, vec!["journal@example.com"]);
        let facet_candidates = load_facet_candidates(&root, "work").expect("load facet candidates");
        assert!(facet_candidates[0].emails.is_empty());
        fs::remove_dir_all(root).expect("cleanup emails root");
    }

    #[test]
    fn messaging_sender_pronouns_resolve_to_unique_live_admissible_principal_only() {
        let root = temp_root("messaging-sender-principal");
        write_json(
            &root,
            "entities/alice_dir/entity.json",
            json!({"id":"alice","name":"Alice Owner","type":"Person","is_principal":true}),
        );
        // Legacy bogus "Me" entity must never intercept owner self-pronouns.
        write_json(
            &root,
            "entities/me/entity.json",
            json!({"name":"Me","type":"Person"}),
        );
        write_json(
            &root,
            "entities/bob/entity.json",
            json!({"name":"Bob Example","type":"Person"}),
        );

        let ctx = EdgeContext {
            path: "20260430/default/090000_300/screen.jsonl".to_owned(),
            day: "20260430".to_owned(),
            facet: String::new(),
        };
        let mut resolver = EdgeResolver::new(&root);
        for pronoun in ["Me", "me", "  MYSELF ", "I", "You", "yourself"] {
            assert_eq!(
                resolver
                    .resolve_messaging_sender(&ctx, pronoun)
                    .expect("resolve pronoun"),
                Some("alice_dir".to_owned()),
                "{pronoun} should resolve to principal folder"
            );
        }
        assert_eq!(
            resolver
                .resolve_messaging_sender(&ctx, "Bob Example")
                .expect("resolve non-pronoun sender"),
            Some("bob".to_owned())
        );

        // Standard resolution (copresence/event/document) is unchanged and does NOT
        // silently remap pronouns to the principal folder.
        assert_eq!(
            resolver.resolve(&ctx, "Me").expect("standard resolve"),
            Some("me".to_owned())
        );

        // Identity-map collision loser carrying is_principal: true must NOT disable
        // principal_dir(): winner stays the unique live principal.
        write_json(
            &root,
            "entities/z_alice_loser/entity.json",
            json!({"id":"alice","name":"Alice Owner","type":"Person","is_principal":true}),
        );
        let mut resolver = EdgeResolver::new(&root);
        assert_eq!(
            resolver
                .resolve_messaging_sender(&ctx, "Me")
                .expect("winner survives collision loser"),
            Some("alice_dir".to_owned())
        );
        fs::remove_dir_all(root.join("entities/z_alice_loser")).expect("remove loser");

        // Second live principal => ambiguous => None (never falls back to entities/me).
        write_json(
            &root,
            "entities/carol/entity.json",
            json!({"name":"Carol Second","type":"Person","is_principal":true}),
        );
        let mut resolver = EdgeResolver::new(&root);
        assert_eq!(
            resolver
                .resolve_messaging_sender(&ctx, "Me")
                .expect("two principals"),
            None
        );
        fs::remove_dir_all(root.join("entities/carol")).expect("remove second principal");

        // Blocked principal => None (never falls back to entities/me).
        write_json(
            &root,
            "entities/alice_dir/entity.json",
            json!({"id":"alice","name":"Alice Owner","type":"Person","is_principal":true,"blocked":true}),
        );
        let mut resolver = EdgeResolver::new(&root);
        assert_eq!(
            resolver
                .resolve_messaging_sender(&ctx, "Me")
                .expect("blocked principal"),
            None
        );

        // Placeholder-named principal => None.
        write_json(
            &root,
            "entities/alice_dir/entity.json",
            json!({"id":"alice","name":"Speaker 1","type":"Person","is_principal":true}),
        );
        let mut resolver = EdgeResolver::new(&root);
        assert_eq!(
            resolver
                .resolve_messaging_sender(&ctx, "Me")
                .expect("placeholder principal"),
            None
        );

        // Non-Person principal => None.
        write_json(
            &root,
            "entities/alice_dir/entity.json",
            json!({"id":"alice","name":"Alice Tool","type":"Tool","is_principal":true}),
        );
        let mut resolver = EdgeResolver::new(&root);
        assert_eq!(
            resolver
                .resolve_messaging_sender(&ctx, "Me")
                .expect("non-person principal"),
            None
        );

        fs::remove_dir_all(root).expect("cleanup messaging principal root");
    }

    /// Saving a tool called what a person is called costs the person none of
    /// what is said of them, and takes nothing of the tool's.
    #[test]
    fn a_tool_named_like_a_person_takes_none_of_their_connections() {
        let context = EdgeContext {
            path: "20260430/default/090000_300/screen.jsonl".to_owned(),
            day: "20260430".to_owned(),
            facet: "work".to_owned(),
        };
        let mut wrong = Vec::new();
        for (person, tool) in [("atlas", "atlas_2"), ("atlas_2", "atlas")] {
            for spelled in ["Atlas", "ATLAS"] {
                let root = temp_root("person-and-tool");
                for (id, name, kind) in [(person, spelled, "Person"), (tool, "Atlas", "Tool")] {
                    let identity = json!({"id": id, "name": name, "type": kind});
                    write_json(&root, &format!("entities/{id}/entity.json"), identity);
                    let link = json!({"entity_id": id});
                    write_json(
                        &root,
                        &format!("facets/work/entities/{id}/entity.json"),
                        link,
                    );
                }
                let mut resolver = EdgeResolver::new(&root);
                let mut typed = |kind| {
                    resolver
                        .resolve_typed(&context, "Atlas", Some(kind))
                        .unwrap()
                };
                let found = [
                    ("a person's connection", typed("Person"), person),
                    ("a tool's connection", typed("Tool"), tool),
                    ("a project's connection", typed("Project"), tool),
                    (
                        "a name on a call",
                        resolver.resolve_confident(&context, "Atlas").unwrap(),
                        person,
                    ),
                    (
                        "a message's sender",
                        resolver
                            .resolve_messaging_sender(&context, "Atlas")
                            .unwrap(),
                        person,
                    ),
                    (
                        "a calendar guest",
                        KnownPeople::load(&root)
                            .unwrap()
                            .invitee(Some("Atlas"), None)
                            .and_then(|guest| guest.id.clone()),
                        person,
                    ),
                ];
                for (what, found, expected) in found {
                    if found.as_deref() != Some(expected) {
                        wrong.push(format!(
                            "{what}, person {person} spelled {spelled}: {found:?}"
                        ));
                    }
                }
                fs::remove_dir_all(root).expect("cleanup person-and-tool root");
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn edge_resolver_applies_person_only_title_and_principal_polite_guards() {
        let root = temp_root("polite-guards");
        write_json(
            &root,
            "entities/tanaka_co/entity.json",
            json!({"id":"tanaka_co","name":"田中","type":"Company"}),
        );
        write_json(
            &root,
            "entities/sato_person/entity.json",
            json!({"id":"sato_person","name":"佐藤","type":"Person"}),
        );
        write_json(
            &root,
            "entities/yamada_bucho/entity.json",
            json!({"id":"yamada_bucho","name":"山田","aka":["山田部長"],"type":"Person"}),
        );
        write_json(
            &root,
            "entities/yamada_kacho/entity.json",
            json!({"id":"yamada_kacho","name":"山田課長","type":"Person"}),
        );
        write_json(
            &root,
            "entities/owner_kim/entity.json",
            json!({"id":"owner_kim","name":"김민수","type":"Person","is_principal":true}),
        );
        write_json(
            &root,
            "entities/colleague_kim/entity.json",
            json!({"id":"colleague_kim","name":"김민수 과장","type":"Person"}),
        );

        let ctx = EdgeContext {
            path: "notes/test.md".to_owned(),
            day: "20261226".to_owned(),
            facet: String::new(),
        };
        let mut resolver = EdgeResolver::new(&root);
        // Person polite matches cleanly in both Standard and Confident modes.
        assert_eq!(
            resolver.resolve(&ctx, "佐藤さん").unwrap(),
            Some("sato_person".to_owned())
        );
        assert_eq!(
            resolver.resolve_confident(&ctx, "佐藤様").unwrap(),
            Some("sato_person".to_owned())
        );
        // Company("田中") must NOT match Person-polite "田中さん".
        assert_eq!(resolver.resolve(&ctx, "田中さん").unwrap(), None);
        assert_eq!(resolver.resolve_confident(&ctx, "田中さん").unwrap(), None);
        // Conflicting titles on 山田 block polite match for "山田さん".
        assert_eq!(resolver.resolve(&ctx, "山田さん").unwrap(), None);
        assert_eq!(resolver.resolve_confident(&ctx, "山田さん").unwrap(), None);
        // Principal 김민수 shadowed by colleague 김민수 과장 must NOT match "김민수님".
        assert_eq!(resolver.resolve(&ctx, "김민수님").unwrap(), None);
        assert_eq!(resolver.resolve_confident(&ctx, "김민수님").unwrap(), None);

        let known = KnownPeople::load(&root).expect("load known people");
        assert_eq!(
            known
                .invitee(Some("佐藤さん"), None)
                .and_then(|c| c.id.as_deref()),
            Some("sato_person")
        );
        assert_eq!(known.invitee(Some("田中さん"), None), None);
        assert_eq!(known.invitee(Some("山田さん"), None), None);
        assert_eq!(known.invitee(Some("김민수님"), None), None);

        // Editing an entity's type (`Company` -> `Person`) without changing name/aka/emails
        // leaves `candidates_digest` untouched while changing `polite_meta_digest`.
        let before_cand = resolver.candidates_digest("").unwrap();
        let before_meta = resolver.polite_meta_digest("").unwrap();
        write_json(
            &root,
            "entities/tanaka_co/entity.json",
            json!({"id":"tanaka_co","name":"田中","type":"Person"}),
        );
        let mut resolver_after = EdgeResolver::new(&root);
        assert_eq!(resolver_after.candidates_digest("").unwrap(), before_cand);
        assert_ne!(resolver_after.polite_meta_digest("").unwrap(), before_meta);
        assert_eq!(
            resolver_after.resolve(&ctx, "田中さん").unwrap(),
            Some("tanaka_co".to_owned())
        );

        // Cross-facet guard and invalidation: principal and titled person linked
        // in `work` must respect a colliding colleague or conflicting title in
        // another facet (`home`) or journal-only, and adding that colleague must
        // change `work`'s `polite_meta_digest`.
        let cross_root = temp_root("polite-guards-cross-facet");
        write_json(
            &cross_root,
            "entities/owner_kim/entity.json",
            json!({"id":"owner_kim","name":"김민수","type":"Person","is_principal":true}),
        );
        write_json(
            &cross_root,
            "entities/yamada_bucho/entity.json",
            json!({"id":"yamada_bucho","name":"山田","aka":["山田部長"],"type":"Person"}),
        );
        write_json(
            &cross_root,
            "facets/work/entities/owner_kim/entity.json",
            json!({"entity_id":"owner_kim"}),
        );
        write_json(
            &cross_root,
            "facets/work/entities/yamada_bucho/entity.json",
            json!({"entity_id":"yamada_bucho"}),
        );
        let work_ctx = EdgeContext {
            path: "facets/work/entities/20261226.jsonl".to_owned(),
            day: "20261226".to_owned(),
            facet: "work".to_owned(),
        };
        let mut work_before = EdgeResolver::new(&cross_root);
        assert_eq!(
            work_before.resolve(&work_ctx, "김민수님").unwrap(),
            Some("owner_kim".to_owned())
        );
        assert_eq!(
            work_before.resolve(&work_ctx, "山田さん").unwrap(),
            Some("yamada_bucho".to_owned())
        );
        assert_eq!(
            work_before
                .resolve_typed(&work_ctx, "山田さん", Some("Company"))
                .unwrap(),
            None
        );
        let work_cand_before = work_before.candidates_digest("work").unwrap();
        let work_meta_before = work_before.polite_meta_digest("work").unwrap();

        // Add colliding colleague and conflicting-title person in `home` only.
        write_json(
            &cross_root,
            "entities/colleague_kim/entity.json",
            json!({"id":"colleague_kim","name":"김민수 과장","type":"Person"}),
        );
        write_json(
            &cross_root,
            "entities/yamada_kacho/entity.json",
            json!({"id":"yamada_kacho","name":"山田課長","type":"Person"}),
        );
        write_json(
            &cross_root,
            "facets/home/entities/colleague_kim/entity.json",
            json!({"entity_id":"colleague_kim"}),
        );
        write_json(
            &cross_root,
            "facets/home/entities/yamada_kacho/entity.json",
            json!({"entity_id":"yamada_kacho"}),
        );

        let mut work_after = EdgeResolver::new(&cross_root);
        assert_eq!(
            work_after.candidates_digest("work").unwrap(),
            work_cand_before
        );
        assert_ne!(
            work_after.polite_meta_digest("work").unwrap(),
            work_meta_before
        );
        assert_eq!(work_after.resolve(&work_ctx, "김민수님").unwrap(), None);
        assert_eq!(work_after.resolve(&work_ctx, "山田さん").unwrap(), None);
        fs::remove_dir_all(cross_root).expect("cleanup cross-facet polite guards root");

        fs::remove_dir_all(root).expect("cleanup polite guards root");
    }
}
