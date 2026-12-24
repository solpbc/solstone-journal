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

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_entity_matching::{
    EntityNameCandidate, ExclusionKeys, NameProbe, normalize_resolution_query,
};
use solstone_core_journal_io::PathError;
use solstone_core_journal_io::durability::{ArtifactId, DurableObservation, observe_json_durable};

use super::facet_links::{LinkDirs, is_folder_name};
use super::identity::{IdentityObservation, IdentitySnapshot, observe_entity_identity};
use super::lifecycle::value_is_truthy;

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
}

impl fmt::Display for HideUndecidable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (what, path, detail) = match self {
            Self::HiddenNames { path, detail } => ("the facet's hidden names", path, detail),
            Self::Links { path, detail } => ("the facet's entity links", path, detail),
            Self::Link { path, detail } => ("an entity link", path, detail),
            Self::Entity { path, detail } => ("a hidden entity", path, detail),
        };
        write!(
            formatter,
            "can't tell what is hidden: {what} at {} can't be read: {detail}",
            path.display()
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
    keys: ExclusionKeys,
}

impl HidingEntity {
    /// Whether this entity keeps the detected name hidden.
    pub fn covers(&self, name: &str) -> bool {
        self.keys.contains(name)
    }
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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HiddenKeys {
    owner: HashSet<String>,
    entities: Vec<HidingEntity>,
}

impl HiddenKeys {
    /// What hides the detected `name`, the owner's own hide first.
    pub fn hidden_by(&self, name: &str) -> Option<HiddenBy<'_>> {
        let probe = NameProbe::new(name);
        if self.owner.contains(probe.normalized()) {
            return Some(HiddenBy::Owner);
        }
        self.entity_probe(&probe).map(HiddenBy::Entity)
    }

    /// Whether the detected `name` is hidden in the facet, by either kind.
    pub fn is_hidden(&self, name: &str) -> bool {
        self.hidden_by(name).is_some()
    }

    /// Whether the owner hid the detected `name` itself.
    pub fn hidden_by_owner(&self, name: &str) -> bool {
        self.owner.contains(&hidden_name_key(name))
    }

    /// The first hidden entity that matches the detected `name`.
    pub fn hidden_by_entity(&self, name: &str) -> Option<&HidingEntity> {
        self.entity_probe(&NameProbe::new(name))
    }

    fn entity_probe(&self, probe: &NameProbe<'_>) -> Option<&HidingEntity> {
        self.entities
            .iter()
            .find(|entity| entity.keys.contains_probe(probe))
    }

    /// The hidden entities linked in the facet, in link-folder order.
    pub fn entities(&self) -> &[HidingEntity] {
        &self.entities
    }

    /// The normalized names the owner hid directly in this facet's `hidden-names.json`.
    pub fn owner_names(&self) -> &HashSet<String> {
        &self.owner
    }

    /// Whether the link folder `folder` is marked by a hide.
    pub fn hides_folder(&self, folder: &str) -> bool {
        self.entities.iter().any(|entity| entity.folder == folder)
    }

    /// Add everything the facet keeps hidden to `keys`, which then covers
    /// every name [`Self::is_hidden`] says is hidden.
    pub fn add_to(&self, keys: &mut ExclusionKeys) {
        for name in &self.owner {
            keys.add_normalized_key(name);
        }
        for entity in &self.entities {
            keys.add_keys(&entity.keys);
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
    facet_hidden_keys_given(journal, facet, &HashMap::new())
}

/// [`facet_hidden_keys`] for a caller that has read the journal's entities
/// already, by folder name. An entity it hasn't is read here.
pub fn facet_hidden_keys_given(
    journal: &Path,
    facet: &str,
    given: &HashMap<String, IdentitySnapshot>,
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
    let mut entities = Vec::new();
    let mut read: HashMap<String, Option<IdentitySnapshot>> = HashMap::new();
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
            let Ok(identity) = identity_of(journal, &link.entity_id, given, &mut read) else {
                continue;
            };
            if identity.is_some_and(is_hidden_entity) {
                entities.push(hiding_entity(
                    folder,
                    &link.entity_id,
                    &link.value,
                    identity,
                ));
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
        let identity = identity_of(journal, &link.entity_id, given, &mut read)?;
        // A detached link without the hide's mark hides only when its entity
        // is hidden: the owner detached it before the hide, the hide came
        // before the mark existed, or a block was interrupted after saving.
        if !marked && !identity.is_some_and(is_hidden_entity) {
            continue;
        }
        entities.push(hiding_entity(
            folder,
            &link.entity_id,
            &link.value,
            identity,
        ));
    }
    Ok(HiddenKeys { owner, entities })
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

/// The identity in the folder `entity_id`: `given`, or read once and kept in
/// `read`. `None` when there is none.
fn identity_of<'a>(
    journal: &Path,
    entity_id: &str,
    given: &'a HashMap<String, IdentitySnapshot>,
    read: &'a mut HashMap<String, Option<IdentitySnapshot>>,
) -> Result<Option<&'a IdentitySnapshot>, HideUndecidable> {
    if let Some(identity) = given.get(entity_id) {
        return Ok(Some(identity));
    }
    if !read.contains_key(entity_id) {
        let identity = read_identity_strict(journal, entity_id)?;
        read.insert(entity_id.to_owned(), identity);
    }
    Ok(read[entity_id].as_ref())
}

/// An entity's identity, `None` when there is no file, an error when the file
/// is there and can't be read.
fn read_identity_strict(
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
    let mut keys = ExclusionKeys::default();
    keys.add_candidate(&EntityNameCandidate {
        id: Some(entity_id.to_owned()),
        name: name.clone(),
        aka,
        emails,
    });
    HidingEntity {
        folder,
        id: entity_id.to_owned(),
        name,
        keys,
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
            && read_identity_strict(journal, &link.entity_id)
                .ok()
                .flatten()
                .is_some_and(|identity| is_hidden_entity(&identity)));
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
    Ok(read_identity_strict(journal, &link.entity_id)?
        .is_some_and(|identity| is_hidden_entity(&identity)))
}
