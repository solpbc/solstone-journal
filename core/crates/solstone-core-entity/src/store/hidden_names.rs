// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The names an owner hid in a facet, and what a facet keeps hidden.
//!
//! A facet's hidden names live in `facets/<facet>/hidden-names.json`:
//!
//! ```json
//! {"names": [{"name": "Bob Smith", "hidden_at": "2026-11-11T07:00:00Z"}]}
//! ```
//!
//! `name` is the name as the owner saw it when they hid it. A detected name is
//! hidden by an entry when the two have the same `normalize_resolution_query`
//! key, the key detection itself matches names on; the key is worked out on
//! every read and never stored. The facets store is the only writer.
//!
//! [`facet_hidden_keys`] adds the names a hidden entity keeps hidden in the
//! facet: the keys of every detached link folder that a hide marked
//! (`detached_by: "hide"`) or whose entity is hidden (`blocked`). It reads links and entities strictly, and when something it needs
//! can't be read it answers [`HideUndecidable`] rather than guessing.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::{Value, json};
use solstone_core_entity_matching::{
    EntityNameCandidate, ExclusionKeys, KindKeys, NameOf, NameProbe, PoliteCandidateMeta,
    PoliteGuards, normalize_resolution_query, polite_base_normalized,
};
use solstone_core_journal_io::PathError;
use solstone_core_journal_io::durability::{ArtifactId, DurableObservation, observe_json_durable};

use super::create::journal_identity_names;
use super::facet_links::{LinkDirs, is_folder_name};
use super::identity::{IdentityObservation, IdentitySnapshot, observe_entity_identity};
use super::journal_entities::{
    entity_type_is_person, identity_names, is_shown_person, load_journal_polite_guards,
    polite_guards_from_identities, record_entity_value_into_polite_guards,
};
use super::lifecycle::{identity_is_principal, value_is_truthy};
use super::map::{id_claim, resolved_identities};

/// The file name of a facet's hidden names, in the facet's folder.
pub const HIDDEN_NAMES_FILE: &str = "hidden-names.json";

/// The `detached_by` value a hide writes on an entity's links.
pub const HIDE_DETACHED_BY: &str = "hide";

/// A facet's hidden-names file, relative to the journal.
pub fn hidden_names_rel(facet: &str) -> String {
    format!("facets/{facet}/{HIDDEN_NAMES_FILE}")
}

/// The key a hidden name is matched on.
pub fn hidden_name_key(name: &str) -> String {
    normalize_resolution_query(name)
}

/// One name the owner hid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiddenName {
    /// The name as the owner saw it.
    pub name: String,
    /// When the owner hid it (RFC 3339).
    pub hidden_at: String,
}

impl HiddenName {
    /// The key this name is matched on.
    pub fn key(&self) -> String {
        hidden_name_key(&self.name)
    }
}

/// What a facet's hidden-names file holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HiddenNames {
    /// No file: the owner has hidden no name here.
    Absent,
    /// The file's names, in the order they were hidden.
    Present(Vec<HiddenName>),
    /// The file exists but can't be read or isn't a valid record. It is left
    /// exactly as found.
    Damaged { path: PathBuf, detail: String },
}

impl HiddenNames {
    /// The names, empty when absent; the damage when damaged.
    pub fn names(&self) -> Result<&[HiddenName], (&Path, &str)> {
        match self {
            Self::Absent => Ok(&[]),
            Self::Present(names) => Ok(names),
            Self::Damaged { path, detail } => Err((path, detail)),
        }
    }
}

/// Read a facet's hidden names without changing the file.
pub fn read_hidden_names(journal: &Path, facet: &str) -> HiddenNames {
    match read_hidden_names_detailed(journal, facet) {
        Ok(Some(names)) => HiddenNames::Present(names),
        Ok(None) => HiddenNames::Absent,
        Err((path, detail)) => HiddenNames::Damaged {
            path,
            detail: detail.to_string(),
        },
    }
}

#[derive(Debug)]
pub enum HiddenRecordError {
    Path(solstone_core_journal_io::PathError),
    External(String),
    NotObject,
    UnknownField(String),
    MissingList,
    Row { index: usize, issue: HiddenRowError },
}

#[derive(Debug)]
pub enum HiddenRowError {
    NotObject,
    UnknownField(String),
    NotText(&'static str),
    EmptyName,
}

impl fmt::Display for HiddenRowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotObject => f.write_str("not an object"),
            Self::UnknownField(key) => write!(f, "unknown field {key:?}"),
            Self::NotText(key) => write!(f, "{key} is not text"),
            Self::EmptyName => f.write_str("name is empty"),
        }
    }
}

impl fmt::Display for HiddenRecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(error) => error.fmt(f),
            Self::External(detail) => f.write_str(detail),
            Self::NotObject => f.write_str("not a JSON object"),
            Self::UnknownField(key) => write!(f, "unknown field {key:?}"),
            Self::MissingList => f.write_str("names is not a list"),
            Self::Row { index, issue } => write!(f, "name {index}: {issue}"),
        }
    }
}

pub fn read_hidden_names_detailed(
    journal: &Path,
    facet: &str,
) -> Result<Option<Vec<HiddenName>>, (PathBuf, HiddenRecordError)> {
    let rel = hidden_names_rel(facet);
    let path = solstone_core_journal_io::contained_path(journal, &rel)
        .map_err(|error| (journal.join(&rel), HiddenRecordError::Path(error)))?;
    match observe_json_durable::<Value>(ArtifactId::FacetHiddenNames, &path) {
        DurableObservation::Absent => Ok(None),
        DurableObservation::Present(value) => names_from_value(&value)
            .map(Some)
            .map_err(|error| (path, error)),
        DurableObservation::Malformed { path, source } => {
            Err((path, HiddenRecordError::External(source.to_string())))
        }
        DurableObservation::Unreadable { path, source } => {
            Err((path, HiddenRecordError::External(source.to_string())))
        }
    }
}

/// Decode the bytes of a hidden-names file. Empty bytes hold no names, as an
/// absent file does; anything else must be a valid record.
pub fn decode_hidden_names(bytes: &[u8]) -> Result<Vec<HiddenName>, String> {
    if bytes.trim_ascii().is_empty() {
        return Ok(Vec::new());
    }
    let value: Value = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    names_from_value(&value).map_err(|error| error.to_string())
}

/// Encode names as the file's bytes, in the order given.
pub fn encode_hidden_names(names: &[HiddenName]) -> Vec<u8> {
    let names: Vec<Value> = names
        .iter()
        .map(|entry| json!({"name": entry.name, "hidden_at": entry.hidden_at}))
        .collect();
    let mut bytes =
        serde_json::to_vec_pretty(&json!({ "names": names })).expect("hidden names serialize");
    bytes.push(b'\n');
    bytes
}

fn names_from_value(value: &Value) -> Result<Vec<HiddenName>, HiddenRecordError> {
    let root = value.as_object().ok_or(HiddenRecordError::NotObject)?;
    if let Some(key) = root.keys().find(|key| key.as_str() != "names") {
        return Err(HiddenRecordError::UnknownField(key.clone()));
    }
    let rows = root
        .get("names")
        .and_then(Value::as_array)
        .ok_or(HiddenRecordError::MissingList)?;
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            name_from_value(row).map_err(|issue| HiddenRecordError::Row { index, issue })
        })
        .collect()
}

fn name_from_value(value: &Value) -> Result<HiddenName, HiddenRowError> {
    let row = value.as_object().ok_or(HiddenRowError::NotObject)?;
    if let Some(key) = row
        .keys()
        .find(|key| !matches!(key.as_str(), "name" | "hidden_at"))
    {
        return Err(HiddenRowError::UnknownField(key.clone()));
    }
    let text = |key: &'static str| {
        row.get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(HiddenRowError::NotText(key))
    };
    let name = text("name")?;
    if name.trim().is_empty() {
        return Err(HiddenRowError::EmptyName);
    }
    Ok(HiddenName {
        name,
        hidden_at: text("hidden_at")?,
    })
}

/// Why a facet's hides can't be decided. Nothing was changed.
#[derive(Debug)]
pub enum HideUndecidable {
    /// The facet's hidden-names file is damaged.
    HiddenNames { path: PathBuf, detail: String },
    /// The facet's link folders can't be listed.
    Links { path: PathBuf, detail: String },
    /// A link folder's `entity.json` can't be read.
    Link { path: PathBuf, detail: String },
    /// A hidden entity's `entity.json` exists but can't be read.
    Entity { path: PathBuf, detail: String },
}

impl HideUndecidable {
    /// The file or folder that couldn't be read.
    pub fn path(&self) -> &Path {
        match self {
            Self::HiddenNames { path, .. }
            | Self::Links { path, .. }
            | Self::Link { path, .. }
            | Self::Entity { path, .. } => path,
        }
    }

    /// What couldn't be read, naming nothing.
    pub fn what(&self) -> &'static str {
        match self {
            Self::HiddenNames { .. } => "the facet's hidden names",
            Self::Links { .. } => "the facet's entity links",
            Self::Link { .. } => "an entity link",
            Self::Entity { .. } => "a hidden entity",
        }
    }
}

impl fmt::Display for HideUndecidable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::HiddenNames { detail, .. }
        | Self::Links { detail, .. }
        | Self::Link { detail, .. }
        | Self::Entity { detail, .. }) = self;
        write!(
            formatter,
            "can't tell what is hidden: {} at {} can't be read: {detail}",
            self.what(),
            self.path().display()
        )
    }
}

impl std::error::Error for HideUndecidable {}

/// A hidden entity linked in a facet, and the keys it keeps hidden there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidingEntity {
    /// The link folder's name under `facets/<facet>/entities/`.
    pub folder: String,
    /// The entity's id.
    pub id: String,
    /// The entity's name, or its id when it has none on record.
    pub name: String,
    /// Exact/case-insensitive/email/slug keys (never polite-expanded).
    keys: ExclusionKeys,
    /// The entity's type, or its link's when it has none on record.
    entity_type: Option<String>,
    is_person: bool,
    is_principal: bool,
    /// Raw Layer A polite bases of this entity's `name` and `aka` (empty for
    /// non-`Person` entities). Evaluated against whole-journal `PoliteGuards`
    /// lazily only when a probe actually matches a polite base.
    polite_bases: HashSet<String>,
    /// Written `name` and `aka` forms (for `Person` entities) recorded into
    /// `conflicting_titles` when guards are initialized.
    title_forms: Vec<String>,
}

impl HidingEntity {
    /// Whether it is a person.
    pub fn is_person(&self) -> bool {
        self.is_person
    }

    fn left_out(&self, asked: NameOf) -> bool {
        asked.leaves_out(PoliteCandidateMeta::typed(
            self.entity_type.as_deref(),
            self.is_principal,
        ))
    }
}

/// What a detected name of `entity_type` was said of. With no type at all,
/// nothing says, and a hidden person and a hidden place of that name each
/// hide it.
fn asked_of(entity_type: Option<&str>) -> NameOf {
    entity_type.map_or(NameOf::UNKNOWN, |entity_type| {
        NameOf::typed(Some(entity_type))
    })
}

/// What keeps a detected name hidden in a facet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiddenBy<'a> {
    /// The owner hid the name itself.
    Owner,
    /// A hidden entity linked in the facet matches the name.
    Entity(&'a HidingEntity),
}

/// Everything a facet keeps hidden: the owner's hidden names and the keys of
/// every hidden entity linked there.
#[derive(Debug, Default)]
pub struct HiddenKeys {
    owner: HashSet<String>,
    entities: Vec<HidingEntity>,
    journal: PathBuf,
    /// What the people linked in the facet who aren't hidden go by, normalized.
    linked: HashSet<String>,
    polite_guards: OnceLock<Option<PoliteGuards>>,
}

impl Clone for HiddenKeys {
    fn clone(&self) -> Self {
        let polite_guards = OnceLock::new();
        if let Some(cached) = self.polite_guards.get() {
            let _ = polite_guards.set(cached.clone());
        }
        Self {
            owner: self.owner.clone(),
            entities: self.entities.clone(),
            journal: self.journal.clone(),
            linked: self.linked.clone(),
            polite_guards,
        }
    }
}

impl PartialEq for HiddenKeys {
    fn eq(&self, other: &Self) -> bool {
        self.owner == other.owner && self.entities == other.entities
    }
}

impl Eq for HiddenKeys {}

impl HiddenKeys {
    fn polite_guards(&self) -> Option<&PoliteGuards> {
        self.polite_guards
            .get_or_init(|| {
                if self.journal.as_os_str().is_empty() {
                    return None;
                }
                // Fail closed on I/O/containment errors by returning `None`,
                // which disables unguarded Layer A polite expansion rather than
                // failing open with an empty guard table.
                let mut guards = load_journal_polite_guards(&self.journal).ok()?;
                for entity in &self.entities {
                    if entity.is_person {
                        guards.record_blocked_person_forms(
                            entity.title_forms.iter().map(String::as_str),
                        );
                    }
                }
                Some(guards)
            })
            .as_ref()
    }

    /// What hides the detected `name`, the owner's own hide first.
    pub fn hidden_by(&self, name: &str) -> Option<HiddenBy<'_>> {
        self.hidden_by_typed(name, None)
    }

    /// What hides the detected `name` of `entity_type`, applying Layer A
    /// polite-honorific matching only for `Person` (or untyped) probes. A
    /// hidden place doesn't hide a person of its name, nor a hidden person a
    /// place; a name the owner hid is hidden whatever it is of.
    pub fn hidden_by_typed(&self, name: &str, entity_type: Option<&str>) -> Option<HiddenBy<'_>> {
        self.hidden_by_inner(name, asked_of(entity_type))
    }

    /// What hides `name` without Layer A polite-honorific matching.
    pub fn hidden_by_without_polite(&self, name: &str) -> Option<HiddenBy<'_>> {
        self.hidden_by_inner(name, NameOf::UNKNOWN.as_written())
    }

    fn hidden_by_inner(&self, name: &str, asked: NameOf) -> Option<HiddenBy<'_>> {
        let probe = NameProbe::new(name);
        if self.owner.contains(probe.normalized()) {
            return Some(HiddenBy::Owner);
        }
        self.entity_probe_inner(&probe, asked).map(HiddenBy::Entity)
    }

    /// Whether the detected `name` is hidden in the facet, by either kind.
    pub fn is_hidden(&self, name: &str) -> bool {
        self.hidden_by(name).is_some()
    }

    /// Whether the detected `name` of `entity_type` is hidden in the facet.
    pub fn is_hidden_typed(&self, name: &str, entity_type: Option<&str>) -> bool {
        self.hidden_by_typed(name, entity_type).is_some()
    }

    /// Whether `name` is hidden in the facet without Layer A polite-honorific matching.
    pub fn is_hidden_without_polite(&self, name: &str) -> bool {
        self.hidden_by_without_polite(name).is_some()
    }

    /// Whether the saved entity's `name` or id is hidden in the facet, by
    /// neither the other of a person and a place nor a polite form.
    pub fn is_hidden_as_written(&self, name: &str, entity_type: Option<&str>) -> bool {
        self.hidden_by_inner(name, NameOf::typed(entity_type).as_written())
            .is_some()
    }

    /// Whether the owner hid the detected `name` itself.
    pub fn hidden_by_owner(&self, name: &str) -> bool {
        self.owner.contains(&hidden_name_key(name))
    }

    /// The first hidden entity that matches the detected `name`.
    pub fn hidden_by_entity(&self, name: &str) -> Option<&HidingEntity> {
        self.hidden_by_entity_typed(name, None)
    }

    /// The first hidden entity that matches the detected `name` of `entity_type`.
    pub fn hidden_by_entity_typed(
        &self,
        name: &str,
        entity_type: Option<&str>,
    ) -> Option<&HidingEntity> {
        self.entity_probe_inner(&NameProbe::new(name), asked_of(entity_type))
    }

    fn entity_probe_inner(&self, probe: &NameProbe<'_>, asked: NameOf) -> Option<&HidingEntity> {
        // A name that only a hidden person's id reads like is shown once
        // someone else has it. Everyone in the journal is read to tell only
        // when no one linked in the facet does.
        let is_someone_elses = || {
            self.linked.contains(probe.normalized())
                || (self.polite_guards())
                    .and_then(|guards| guards.spellings_like(probe.name()))
                    .is_some_and(|names| names.contains(probe.normalized()))
        };
        let covers = |entity: &HidingEntity| {
            if entity.is_person {
                entity.keys.covers_name(probe)
                    || (entity.keys.may_read_as(probe) && !is_someone_elses())
            } else {
                entity.keys.contains_probe_without_polite(probe)
            }
        };
        if let Some(exact) =
            (self.entities.iter()).find(|entity| !entity.left_out(asked) && covers(entity))
        {
            return Some(exact);
        }
        if !asked.allows_polite() {
            return None;
        }
        let probe_base = probe.polite_base();
        if probe_base.is_empty() {
            return None;
        }
        self.entities.iter().find(|entity| {
            entity.is_person
                && entity.polite_bases.contains(probe_base)
                && self.polite_guards().is_some_and(|guards| {
                    guards.allows_polite_base(true, entity.is_principal, probe_base)
                })
        })
    }

    /// The hidden entities linked in the facet, in link-folder order.
    pub fn entities(&self) -> &[HidingEntity] {
        &self.entities
    }

    /// The normalized names the owner hid directly in this facet's `hidden-names.json`.
    pub fn owner_names(&self) -> &HashSet<String> {
        &self.owner
    }

    /// Whether a person is hidden here, and not only names or things.
    pub fn hides_a_person(&self) -> bool {
        self.entities.iter().any(|entity| entity.is_person)
    }

    /// The names, normalized, that the people hidden here leave to a saved
    /// person who goes by them.
    pub fn left_to_others(&self, guards: &PoliteGuards) -> BTreeSet<String> {
        let mut keys = ExclusionKeys::default();
        for entity in self.entities.iter().filter(|entity| entity.is_person) {
            keys.add_keys(&entity.keys);
        }
        keys.leave_to_others(guards);
        keys.left_to_others().clone()
    }

    /// Whether the saved entity `id`, kept in `folder`, is hidden in the facet
    /// by its id. A person's is compared with ids alone: how their name reads
    /// may be how someone else's is written.
    pub fn hides_saved(&self, id: &str, folder: &str, entity_type: Option<&str>) -> bool {
        (self.entities.iter()).any(|hidden| hidden.id == id || hidden.folder == folder)
            || (!entity_type_is_person(entity_type) && self.is_hidden_as_written(id, entity_type))
    }

    /// Whether the link folder `folder` is marked by a hide.
    pub fn hides_folder(&self, folder: &str) -> bool {
        self.entities.iter().any(|entity| entity.folder == folder)
    }

    /// Add everything the facet keeps hidden to `keys`, which then covers
    /// every name [`Self::is_hidden_typed`] says is hidden.
    pub fn add_to(&self, keys: &mut KindKeys) {
        for name in &self.owner {
            keys.of_any().add_normalized_key(name);
        }
        for entity in &self.entities {
            keys.of(entity.entity_type.as_deref())
                .add_keys(&entity.keys);
        }
        let has_polite = self
            .entities
            .iter()
            .any(|entity| entity.is_person && !entity.polite_bases.is_empty());
        if has_polite && let Some(guards) = self.polite_guards() {
            for entity in &self.entities {
                if !entity.is_person {
                    continue;
                }
                for base in &entity.polite_bases {
                    if guards.allows_polite_base(true, entity.is_principal, base) {
                        keys.of(entity.entity_type.as_deref()).add_polite_base(base);
                    }
                }
            }
        }
    }

    /// Whether nothing is hidden in the facet.
    pub fn is_empty(&self) -> bool {
        self.owner.is_empty() && self.entities.is_empty()
    }
}

/// Everything `facet` keeps hidden: the names in its `hidden-names.json` and
/// the keys of each hidden entity's link folder there.
///
/// Per link folder: an attached link hides only when its entity is `blocked`
/// (a damaged entity file leaves it visible). A detached link marked by a hide (`detached_by: "hide"`) hides. A detached
/// link without the mark hides when its entity is `blocked`. A hiding link's
/// keys are its entity's name, aliases, emails and id, read straight from
/// `entities/<id>/entity.json`; when that file is absent the link's own id and
/// name stand in (and an unmarked link then stays visible).
///
/// Undecidable when the hidden-names file is damaged, when any link file in
/// the facet can't be read (it might be a hide), or when a detached link's
/// entity file exists but can't be read (whether it hides, or what, is
/// unknown).
pub fn facet_hidden_keys(journal: &Path, facet: &str) -> Result<HiddenKeys, HideUndecidable> {
    facet_hidden_keys_inner(journal, facet, None)
}

/// [`facet_hidden_keys`] for a caller that has already read the journal's
/// complete `entities/` map by folder name. An entity whose folder is absent
/// from `given` is read on demand, while whole-journal Layer A polite guards are
/// derived from `given` plus those on-demand reads without re-scanning
/// `entities/`.
pub fn facet_hidden_keys_given(
    journal: &Path,
    facet: &str,
    given: &HashMap<String, IdentitySnapshot>,
) -> Result<HiddenKeys, HideUndecidable> {
    facet_hidden_keys_inner(journal, facet, Some(given))
}

fn facet_hidden_keys_inner(
    journal: &Path,
    facet: &str,
    given: Option<&HashMap<String, IdentitySnapshot>>,
) -> Result<HiddenKeys, HideUndecidable> {
    let owner = match read_hidden_names(journal, facet) {
        HiddenNames::Absent => HashSet::new(),
        HiddenNames::Present(names) => names.iter().map(HiddenName::key).collect(),
        HiddenNames::Damaged { path, detail } => {
            return Err(HideUndecidable::HiddenNames { path, detail });
        }
    };
    let dirs = LinkDirs::for_facet(journal, facet);
    let links = dirs.read_links().map_err(|error| HideUndecidable::Links {
        path: journal.join(dirs.entities_rel()),
        detail: error.to_string(),
    })?;
    let mut pending: Vec<(String, String, Value, bool)> = Vec::new();
    let mut identities = LinkedIdentities::new(journal, given);
    for (folder, link) in links {
        let link_path = || journal.join(dirs.link_rel(&folder));
        let link = match link {
            Ok(Some(link)) => link,
            Ok(None) => continue,
            Err(error) => {
                return Err(HideUndecidable::Link {
                    path: link_path(),
                    detail: error.to_string(),
                });
            }
        };
        // An attached link hides only when its entity is hidden: a block
        // interrupted before it detached this link, or a hidden entity an
        // archive brought in attached. Its entity file is read for that and
        // nothing else, so a damaged one leaves the link visible rather than
        // holding back the whole facet.
        if !link.detached() {
            if !is_folder_name(&link.entity_id) {
                continue;
            }
            let Ok(identity) = identities.of(&link.entity_id) else {
                continue;
            };
            if identity.is_some_and(is_hidden_entity) {
                let is_person = hiding_link_is_person(&link.value, identity);
                pending.push((folder, link.entity_id, link.value, is_person));
            }
            continue;
        }
        if !is_folder_name(&link.entity_id) {
            return Err(HideUndecidable::Link {
                path: link_path(),
                detail: format!("'{}' can't be an entity id", link.entity_id),
            });
        }
        let marked =
            link.value.get("detached_by").and_then(Value::as_str) == Some(HIDE_DETACHED_BY);
        let identity = identities.of(&link.entity_id)?;
        // A detached link without the hide's mark hides only when its entity
        // is hidden: the owner detached it before the hide, the hide came
        // before the mark existed, or a block was interrupted after saving.
        if !marked && !identity.is_some_and(is_hidden_entity) {
            continue;
        }
        let is_person = hiding_link_is_person(&link.value, identity);
        pending.push((folder, link.entity_id, link.value, is_person));
    }

    let entities: Vec<HidingEntity> = pending
        .into_iter()
        .map(|(folder, entity_id, link, _)| {
            hiding_entity(folder, &entity_id, &link, identities.found(&entity_id))
        })
        .collect();

    let polite_guards = OnceLock::new();
    let hides_a_person = entities.iter().any(|entity| entity.is_person);
    let mut linked = HashSet::new();
    if hides_a_person {
        for person in (identities.read()).filter(|read| is_shown_person(read.value())) {
            linked.extend(identity_names(person.value()).map(normalize_resolution_query));
        }
    }
    if let Some(preloaded) = given
        && hides_a_person
    {
        let owner_names = journal_identity_names(journal);
        let mut guards =
            polite_guards_from_identities(preloaded, owner_names.iter().map(String::as_str));
        for snapshot in identities.read() {
            record_entity_value_into_polite_guards(&mut guards, snapshot.value());
        }
        for entity in &entities {
            if entity.is_person {
                guards.record_blocked_person_forms(entity.title_forms.iter().map(String::as_str));
            }
        }
        let _ = polite_guards.set(Some(guards));
    }

    Ok(HiddenKeys {
        owner,
        entities,
        journal: journal.to_path_buf(),
        linked,
        polite_guards,
    })
}

fn hiding_link_type<'a>(
    link: &'a Value,
    identity: Option<&'a IdentitySnapshot>,
) -> Option<&'a str> {
    identity
        .and_then(|snapshot| snapshot.value().get("type").and_then(Value::as_str))
        .or_else(|| link.get("type").and_then(Value::as_str))
}

fn hiding_link_is_person(link: &Value, identity: Option<&IdentitySnapshot>) -> bool {
    entity_type_is_person(hiding_link_type(link, identity))
}

fn is_hidden_entity(identity: &IdentitySnapshot) -> bool {
    identity.value().get("blocked").is_some_and(value_is_truthy)
}

/// Every file [`facet_hidden_keys`] reads inside the facet, whether or not it
/// is there: the hidden names and each folder's link. The entities' own files
/// are not among them.
pub fn facet_hide_files(journal: &Path, facet: &str) -> Result<Vec<PathBuf>, PathError> {
    let dirs = LinkDirs::for_facet(journal, facet);
    let mut files = vec![journal.join(hidden_names_rel(facet))];
    files.extend(
        (dirs.all_folders()?)
            .iter()
            .map(|folder| journal.join(dirs.link_rel(folder))),
    );
    Ok(files)
}

/// The entities a facet's links name, by the id each link holds. An entity's
/// folder is nearly always named by its id, so that folder is read first and
/// every folder only when it holds no one, or someone else.
struct LinkedIdentities<'a> {
    journal: &'a Path,
    /// The journal's complete `entities/` map by folder name, when the caller
    /// has read it.
    given: Option<&'a HashMap<String, IdentitySnapshot>>,
    /// `given` by effective id, once a link has needed it.
    given_by_id: Option<HashMap<&'a str, &'a IdentitySnapshot>>,
    /// Every entity by effective id, once a link has needed it.
    by_id: Option<HashMap<String, IdentitySnapshot>>,
    /// What was read for each id that `given` doesn't answer.
    read: HashMap<String, Option<IdentitySnapshot>>,
}

impl<'a> LinkedIdentities<'a> {
    fn new(journal: &'a Path, given: Option<&'a HashMap<String, IdentitySnapshot>>) -> Self {
        Self {
            journal,
            given,
            given_by_id: None,
            by_id: None,
            read: HashMap::new(),
        }
    }

    /// The entity whose id is `entity_id`, `None` when there is none, an error
    /// when the folder of that name can't be read. A damaged folder of any
    /// other name says nothing about whose it was, so it holds no one.
    fn of(&mut self, entity_id: &str) -> Result<Option<&IdentitySnapshot>, HideUndecidable> {
        if self.in_given(entity_id).is_none() && !self.read.contains_key(entity_id) {
            let own_folder = match self.given.and_then(|given| given.get(entity_id)) {
                // It holds someone else.
                Some(_) => None,
                None => read_identity_strict(self.journal, entity_id)?
                    .filter(|identity| identity.entity_id() == entity_id),
            };
            if own_folder.is_none()
                && let Some(given) = self.given
            {
                self.given_by_id
                    .get_or_insert_with(|| by_effective_id(given));
            }
            if self.in_given(entity_id).is_none() {
                let identity = match own_folder {
                    None if self.given.is_none() => self.everyone()?.remove(entity_id),
                    own_folder => own_folder,
                };
                self.read.insert(entity_id.to_owned(), identity);
            }
        }
        Ok(self.found(entity_id))
    }

    /// The entity [`Self::of`] found for `entity_id`.
    fn found(&self, entity_id: &str) -> Option<&IdentitySnapshot> {
        self.in_given(entity_id)
            .or_else(|| self.read.get(entity_id)?.as_ref())
    }

    /// The entities that were read, and not given.
    fn read(&self) -> impl Iterator<Item = &IdentitySnapshot> {
        self.read.values().flatten()
    }

    fn in_given(&self, entity_id: &str) -> Option<&'a IdentitySnapshot> {
        self.given?
            .get(entity_id)
            .filter(|identity| identity.entity_id() == entity_id)
            .or_else(|| self.given_by_id.as_ref()?.get(entity_id).copied())
    }

    fn everyone(&mut self) -> Result<&mut HashMap<String, IdentitySnapshot>, HideUndecidable> {
        let everyone = match self.by_id.take() {
            Some(everyone) => everyone,
            None => resolved_identities(self.journal).map_err(|error| HideUndecidable::Entity {
                path: self.journal.join("entities"),
                detail: error.to_string(),
            })?,
        };
        Ok(self.by_id.insert(everyone))
    }
}

/// Folders' identities by effective id, each id's as the identity map has it.
fn by_effective_id(
    folders: &HashMap<String, IdentitySnapshot>,
) -> HashMap<&str, &IdentitySnapshot> {
    let mut held = HashMap::<&str, (&str, &IdentitySnapshot)>::new();
    for (folder, identity) in folders {
        let claim = id_claim(identity.was_written(), folder);
        let kept = held
            .entry(identity.entity_id())
            .or_insert((folder, identity));
        if claim < id_claim(kept.1.was_written(), kept.0) {
            *kept = (folder, identity);
        }
    }
    held.into_iter()
        .map(|(id, (_, identity))| (id, identity))
        .collect()
}

/// The identity in the folder `entity_id`, `None` when there is no file, an
/// error when the file is there and can't be read.
pub fn read_identity_strict(
    journal: &Path,
    entity_id: &str,
) -> Result<Option<IdentitySnapshot>, HideUndecidable> {
    let path = || journal.join("entities").join(entity_id).join("entity.json");
    let observation =
        observe_entity_identity(journal, entity_id).map_err(|error| HideUndecidable::Entity {
            path: path(),
            detail: error.to_string(),
        })?;
    match observation {
        IdentityObservation::Present(snapshot) => Ok(Some(snapshot)),
        IdentityObservation::Absent => Ok(None),
        IdentityObservation::Malformed(detail) | IdentityObservation::Unreadable(detail) => {
            Err(HideUndecidable::Entity {
                path: path(),
                detail,
            })
        }
    }
}

fn hiding_entity(
    folder: String,
    entity_id: &str,
    link: &Value,
    identity: Option<&IdentitySnapshot>,
) -> HidingEntity {
    let text = |source: &Value, key: &str| {
        source
            .get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let mut emails = strings(link.get("emails"));
    let (name, aka) = match identity.map(IdentitySnapshot::value) {
        Some(identity) => {
            emails.extend(strings(identity.get("emails")));
            (
                text(identity, "name").or_else(|| text(link, "name")),
                strings(identity.get("aka")),
            )
        }
        None => (text(link, "name"), strings(link.get("aka"))),
    };
    let name = name.unwrap_or_else(|| entity_id.to_owned());
    let is_person = hiding_link_is_person(link, identity);
    let is_principal = identity.is_some_and(|snapshot| identity_is_principal(snapshot.value()));
    let mut polite_bases = HashSet::new();
    let mut title_forms = Vec::new();
    if is_person {
        for raw in std::iter::once(name.as_str()).chain(aka.iter().map(String::as_str)) {
            if raw.is_empty() {
                continue;
            }
            title_forms.push(raw.to_owned());
            let norm = normalize_resolution_query(raw);
            let base = polite_base_normalized(&norm);
            if !base.is_empty() {
                polite_bases.insert(base.to_owned());
            }
        }
    }
    let candidate = EntityNameCandidate {
        id: Some(entity_id.to_owned()),
        name: name.clone(),
        aka,
        emails,
    };
    let mut keys = ExclusionKeys::default();
    keys.add_candidate_without_polite(&candidate);
    HidingEntity {
        folder,
        id: entity_id.to_owned(),
        name,
        keys,
        entity_type: hiding_link_type(link, identity).map(str::to_owned),
        is_person,
        is_principal,
        polite_bases,
        title_forms,
    }
}

fn strings(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(values)) => values
            .iter()
            .filter_map(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect(),
        Some(Value::String(value)) if !value.is_empty() => vec![value.clone()],
        _ => Vec::new(),
    }
}

/// Whether the link folder `folder` in `facet` belongs to a hidden entity, for
/// that folder alone, by the same per-link rule as [`facet_hidden_keys`]: an
/// attached link is hidden when its entity is `blocked`, a detached link a hide marked is hidden, and a
/// detached link without the mark is hidden when its entity is `blocked`.
///
/// Unlike [`facet_hidden_keys`], nothing else in the facet is read, so a
/// damaged hidden-names file or another folder's damaged link leaves this
/// answer standing. Undecidable when this folder's link can't be read, or when
/// it is detached without the mark and its entity file exists but can't be
/// read.
pub fn link_folder_hidden(
    journal: &Path,
    facet: &str,
    folder: &str,
) -> Result<bool, HideUndecidable> {
    let dirs = LinkDirs::for_facet(journal, facet);
    let link_path = || journal.join(dirs.link_rel(folder));
    let link = match dirs.read_link(folder) {
        Ok(Some(link)) => link,
        Ok(None) => return Ok(false),
        Err(error) => {
            return Err(HideUndecidable::Link {
                path: link_path(),
                detail: error.to_string(),
            });
        }
    };
    if !link.detached() {
        // Hidden only when its entity is: see `facet_hidden_keys`. A damaged
        // entity file leaves an attached link visible.
        return Ok(is_folder_name(&link.entity_id)
            && (LinkedIdentities::new(journal, None).of(&link.entity_id))
                .is_ok_and(|identity| identity.is_some_and(is_hidden_entity)));
    }
    if link.value.get("detached_by").and_then(Value::as_str) == Some(HIDE_DETACHED_BY) {
        return Ok(true);
    }
    if !is_folder_name(&link.entity_id) {
        return Err(HideUndecidable::Link {
            path: link_path(),
            detail: format!("'{}' can't be an entity id", link.entity_id),
        });
    }
    Ok(LinkedIdentities::new(journal, None)
        .of(&link.entity_id)?
        .is_some_and(is_hidden_entity))
}
