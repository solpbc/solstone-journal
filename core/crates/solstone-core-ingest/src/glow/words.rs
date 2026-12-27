// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Typed Glow words endpoint (`GET /app/devices/ingest/glow/words`) with live
//! serve-time privacy verification, read-only confirmed portrait thumbnails,
//! exact response size budgeting, and ETag conditional caching.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::Path;

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_entity::hidden_names::{HiddenKeys, facet_hidden_keys};
use solstone_core_entity::{
    EntityIdentityMap, JournalEntity, faceprints, live_journal_entities_with_malformed_check,
    live_merge_successor_in,
};
use solstone_core_facets::{
    list_scoped_facet_entities_tolerant_with_resolved_ids, observe_declared_facet_inventory,
};
use solstone_core_location::places::{Alias as PlaceAlias, PlaceStore};

use super::{Failure, Result};

const MAX_WORDS: usize = 256;
const MAX_WORD_UTF16_UNITS: usize = 48;
const MAX_PHOTOS: usize = 24;
const MAX_PHOTO_BYTES: usize = 8 * 1024;
const MAX_RESPONSE_BYTES: usize = 256 * 1024;
const PORTRAIT_PX: u32 = 96;
const JPEG_QUALITIES: &[u8] = &[78, 65, 55];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum InternalKind {
    Theme,
    Moment,
    Person,
    Place,
    Project,
    Health,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum WireKind {
    Person,
    Place,
    Project,
    Thing,
}

impl InternalKind {
    const fn wire(self) -> WireKind {
        match self {
            Self::Person => WireKind::Person,
            Self::Place => WireKind::Place,
            Self::Project => WireKind::Project,
            Self::Theme | Self::Moment | Self::Health => WireKind::Thing,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypedFile {
    v: u32,
    entries: Vec<TypedFileEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypedFileEntry {
    word: String,
    display: String,
    kind: InternalKind,
    #[serde(default)]
    entity_id: Option<String>,
}

#[derive(Deserialize)]
struct LedgerFallbackFile {
    version: u32,
    #[serde(default)]
    entries: Vec<LedgerFallbackEntry>,
}

#[derive(Deserialize)]
struct LedgerFallbackEntry {
    word: String,
    kind: InternalKind,
    importance: f64,
    #[serde(default)]
    days_seen: u32,
    #[serde(default)]
    entity_id: Option<String>,
    #[serde(default)]
    display: Option<String>,
}

struct StoredEntry {
    word: String,
    display: String,
    kind: InternalKind,
    entity_id: Option<String>,
}

#[derive(Serialize)]
struct WireWord {
    word: String,
    kind: WireKind,
    display: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    photo: Option<String>,
}

#[derive(Serialize)]
struct WireEnvelope<'a> {
    v: u32,
    rev: &'a str,
    words: &'a [WireWord],
}

fn is_valid_wire_word(word: &str) -> bool {
    !word.is_empty()
        && word.trim() == word
        && !word.chars().any(char::is_control)
        && word.encode_utf16().count() <= MAX_WORD_UTF16_UNITS
        && word.to_lowercase() == word
}

fn is_valid_display(display: &str, word: &str) -> bool {
    !display.is_empty()
        && display.trim() == display
        && !display.chars().any(char::is_control)
        && display.encode_utf16().count() <= MAX_WORD_UTF16_UNITS
        && display.to_lowercase() == word
}

fn is_all_caps_shouting(text: &str) -> bool {
    let mut alpha = 0usize;
    let mut has_lower = false;
    for ch in text.chars() {
        if ch.is_alphabetic() {
            alpha += 1;
            if ch.is_lowercase() {
                has_lower = true;
            }
        }
    }
    alpha > 1 && !has_lower
}

fn clean_location_label(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if s.get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("near "))
    {
        let rest = s[5..].trim();
        if let Some((city, _)) = rest.split_once(',') {
            let city = city.trim();
            if !city.is_empty() && city.split_whitespace().count() <= 3 {
                return Some(city.to_owned());
            }
        }
        return None;
    }
    if let Some((head, _)) = s.split_once(',') {
        let head = head.trim();
        if !head.is_empty() && head.split_whitespace().count() <= 3 {
            return Some(head.to_owned());
        }
    }
    if s.split_whitespace().count() <= 3 && s.chars().count() <= 32 {
        return Some(s.to_owned());
    }
    None
}

fn read_typed(path: &Path) -> Result<Vec<StoredEntry>> {
    let bytes = fs::read(path)?;
    let file: TypedFile = serde_json::from_slice(&bytes).map_err(|_| Failure::Unavailable)?;
    if file.v != 1 || file.entries.len() > MAX_WORDS {
        return Err(Failure::Unavailable);
    }
    let mut seen = HashSet::with_capacity(file.entries.len());
    let mut out = Vec::with_capacity(file.entries.len());
    for entry in file.entries {
        if !is_valid_wire_word(&entry.word)
            || !is_valid_display(&entry.display, &entry.word)
            || !seen.insert(entry.word.clone())
        {
            return Err(Failure::Unavailable);
        }
        if let Some(ref eid) = entry.entity_id
            && (eid.trim() != eid || eid.is_empty() || entry.kind != InternalKind::Person)
        {
            return Err(Failure::Unavailable);
        }
        out.push(StoredEntry {
            word: entry.word,
            display: entry.display,
            kind: entry.kind,
            entity_id: entry.entity_id,
        });
    }
    Ok(out)
}

fn read_ledger(path: &Path) -> Result<Vec<LedgerFallbackEntry>> {
    let bytes = fs::read(path)?;
    let file: LedgerFallbackFile =
        serde_json::from_slice(&bytes).map_err(|_| Failure::Unavailable)?;
    if file.version != 1 {
        return Err(Failure::Unavailable);
    }
    if file
        .entries
        .iter()
        .any(|e| !e.importance.is_finite() || !is_valid_wire_word(&e.word))
    {
        return Err(Failure::Unavailable);
    }
    Ok(file.entries)
}

fn ledger_entry(entry: LedgerFallbackEntry) -> Result<StoredEntry> {
    if let Some(ref eid) = entry.entity_id
        && (eid.trim() != eid || eid.is_empty() || entry.kind != InternalKind::Person)
    {
        return Err(Failure::Unavailable);
    }
    let display = match entry.display {
        Some(disp) => {
            if !is_valid_display(&disp, &entry.word) {
                return Err(Failure::Unavailable);
            }
            disp
        }
        None => entry.word.clone(),
    };
    Ok(StoredEntry {
        word: entry.word,
        display,
        kind: entry.kind,
        entity_id: entry.entity_id,
    })
}

fn read_stored_entries(root: &Path) -> Result<Vec<StoredEntry>> {
    let dir = root.join("config/glow/words");
    if !dir.try_exists()? {
        return Ok(Vec::new());
    }
    let typed_path = dir.join("typed.json");
    if typed_path.try_exists()? {
        return read_typed(&typed_path);
    }

    let ledger_path = dir.join("ledger.json");
    if !ledger_path.try_exists()? {
        return Err(Failure::Unavailable);
    }
    let mut entries = read_ledger(&ledger_path)?;
    entries.sort_by(|a, b| {
        b.importance
            .total_cmp(&a.importance)
            .then_with(|| b.days_seen.cmp(&a.days_seen))
            .then_with(|| a.word.cmp(&b.word))
    });
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in entries {
        if !seen.insert(entry.word.clone()) {
            continue;
        }
        out.push(ledger_entry(entry)?);
        if out.len() >= MAX_WORDS {
            break;
        }
    }
    Ok(out)
}

/// Every stored entry for each word, from the typed list and the whole ledger.
/// Publishing writes one file after another, so they can disagree. A file that
/// can't be read adds nothing.
fn all_stored_entries(root: &Path) -> HashMap<String, Vec<StoredEntry>> {
    let dir = root.join("config/glow/words");
    let typed = read_typed(&dir.join("typed.json")).unwrap_or_default();
    let ledger = read_ledger(&dir.join("ledger.json"))
        .and_then(|entries| entries.into_iter().map(ledger_entry).collect())
        .unwrap_or_else(|_| Vec::new());
    let mut by_word: HashMap<String, Vec<StoredEntry>> = HashMap::new();
    for entry in typed.into_iter().chain(ledger) {
        by_word.entry(entry.word.clone()).or_default().push(entry);
    }
    by_word
}

fn insert_name_and_first(target: &mut HashSet<String>, raw: &str) {
    let low = raw.trim().to_lowercase();
    if low.is_empty() {
        return;
    }
    target.insert(low.clone());
    if let Some(first) = low.split_whitespace().next()
        && !first.is_empty()
    {
        target.insert(first.to_owned());
    }
}

fn contains_word_phrase(haystack_lower: &str, phrase: &str) -> bool {
    let mut start = 0;
    while let Some(rel) = haystack_lower[start..].find(phrase) {
        let idx = start + rel;
        let end = idx + phrase.len();
        let left_ok = haystack_lower[..idx]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let right_ok = haystack_lower[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if left_ok && right_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

fn is_work_only_or_media_desc(desc: &str, has_personal_attach: bool) -> bool {
    let low = desc.to_lowercase();
    const MEDIA_CUES: &[&str] = &[
        "fictional",
        "storyline",
        "character",
        "protagonist",
        "antagonist",
        "contestant",
        "cast member",
        "reality tv",
        "reality show",
        "tv show",
        "television",
        "tv series",
        "actor",
        "actress",
        "comedian",
        "celebrity",
        "influencer",
        "youtuber",
        "streamer",
        "podcast host",
        "athlete",
        "sports team",
        "politician",
        "president",
        "senator",
        "governor",
        "news anchor",
        "journalist",
    ];
    if MEDIA_CUES.iter().any(|cue| contains_word_phrase(&low, cue)) {
        return true;
    }
    if has_personal_attach {
        return false;
    }
    const WORK_ONLY_CUES: &[&str] = &[
        "recruiting",
        "pr review",
        "board member",
        "customer support",
        "investor pitch",
        "investment call",
        "institutional investor",
        "venture capital",
        "startup accelerator",
        "vc firm",
        "professional acquaintance",
    ];
    WORK_ONLY_CUES
        .iter()
        .any(|cue| contains_word_phrase(&low, cue))
}

struct LivePrivacyState {
    hidden_keys: Vec<HiddenKeys>,
    hidden_damaged: bool,
    entities_damaged: bool,
    owner_config_damaged: bool,
    places_damaged: bool,
    owner_entity_id: String,
    identity_map: EntityIdentityMap,
    entities_by_id: HashMap<String, (String, JournalEntity)>,
    blocked_or_owner_person_keys: HashSet<String>,
    blocked_entity_keys: HashSet<String>,
    hidden_or_work_places: HashSet<String>,
    unique_live_person_by_word: HashMap<String, (String, String, String)>,
}

impl LivePrivacyState {
    fn is_hidden_typed(&self, name: &str, entity_type: Option<&str>) -> bool {
        self.hidden_keys
            .iter()
            .any(|keys| keys.is_hidden_typed(name, entity_type))
    }

    fn is_hidden_without_polite(&self, name: &str) -> bool {
        self.hidden_keys
            .iter()
            .any(|keys| keys.is_hidden_without_polite(name))
    }

    fn is_hidden_entity(&self, id: &str, folder: &str, entity_type: Option<&str>) -> bool {
        self.hidden_keys.iter().any(|keys| {
            keys.is_hidden_as_written(id, entity_type)
                || keys
                    .entities()
                    .iter()
                    .any(|hidden| hidden.id == id || hidden.folder == folder)
        })
    }

    fn persons_blocked(&self) -> bool {
        self.hidden_damaged || self.entities_damaged || self.owner_config_damaged
    }

    fn projects_blocked(&self) -> bool {
        self.hidden_damaged || self.entities_damaged
    }

    /// The entry as it may be shown now, with the folder its photo comes from,
    /// or nothing when the owner has hidden or blocked what it names, or when
    /// the state that would say so can't be read.
    fn shown(&self, root: &Path, entry: StoredEntry) -> Option<(WireWord, Option<String>)> {
        match entry.kind {
            InternalKind::Person => {
                if self.persons_blocked()
                    || self.is_hidden_typed(&entry.word, Some("Person"))
                    || self.is_hidden_typed(&entry.display, Some("Person"))
                {
                    return None;
                }
                let mut display = entry.display;
                let photo_folder = if let Some(eid) = entry.entity_id.as_deref() {
                    let live_id = if self.entities_by_id.contains_key(eid) {
                        eid.to_owned()
                    } else {
                        live_merge_successor_in(root, &self.identity_map, eid)?
                    };
                    let (folder, entity) = self.entities_by_id.get(&live_id)?;
                    let is_owner = entity.is_principal()
                        || (!self.owner_entity_id.is_empty() && entity.id == self.owner_entity_id);
                    if entity.is_blocked()
                        || is_owner
                        || entity.entity_type() != Some("Person")
                        || entity_is_hidden(folder, entity, self)
                    {
                        return None;
                    }
                    Some(folder.clone())
                } else {
                    if self.blocked_or_owner_person_keys.contains(&entry.word) {
                        return None;
                    }
                    self.unique_live_person_by_word.get(&entry.word).map(
                        |(_, folder, canon_display)| {
                            if display == entry.word
                                && is_valid_display(canon_display, &entry.word)
                                && !is_all_caps_shouting(canon_display)
                            {
                                display = canon_display.clone();
                            }
                            folder.clone()
                        },
                    )
                };
                Some((
                    WireWord {
                        word: entry.word,
                        kind: WireKind::Person,
                        display,
                        photo: None,
                    },
                    photo_folder,
                ))
            }
            InternalKind::Place => {
                if self.places_damaged
                    || self.hidden_or_work_places.contains(&entry.word)
                    || self.blocked_entity_keys.contains(&entry.word)
                    || self.is_hidden_without_polite(&entry.word)
                    || self.is_hidden_without_polite(&entry.display)
                {
                    return None;
                }
                Some((entry.plain(WireKind::Place), None))
            }
            InternalKind::Project => {
                if self.projects_blocked()
                    || self.blocked_entity_keys.contains(&entry.word)
                    || self.is_hidden_without_polite(&entry.word)
                    || self.is_hidden_without_polite(&entry.display)
                {
                    return None;
                }
                Some((entry.plain(WireKind::Project), None))
            }
            InternalKind::Theme | InternalKind::Moment | InternalKind::Health => {
                if self.blocked_entity_keys.contains(&entry.word)
                    || self.is_hidden_without_polite(&entry.word)
                {
                    return None;
                }
                let kind = entry.kind.wire();
                Some((entry.plain(kind), None))
            }
        }
    }
}

impl StoredEntry {
    fn plain(self, kind: WireKind) -> WireWord {
        WireWord {
            word: self.word,
            kind,
            display: self.display,
            photo: None,
        }
    }
}

/// Of the published `words`, the ones that may be shown now, in the same order.
/// A word is left out when any stored entry for it may not be shown, and one
/// with no entry when any rule would leave out its name.
pub(super) fn keep_shown(root: &Path, words: Vec<String>) -> Vec<String> {
    if words.is_empty() {
        return words;
    }
    let state = load_live_privacy_state(root);
    let mut stored = all_stored_entries(root);
    words
        .into_iter()
        .filter(|word| {
            let entries = stored.remove(word).unwrap_or_else(|| {
                [
                    InternalKind::Person,
                    InternalKind::Place,
                    InternalKind::Project,
                    InternalKind::Theme,
                ]
                .map(|kind| StoredEntry {
                    word: word.clone(),
                    display: word.clone(),
                    kind,
                    entity_id: None,
                })
                .into()
            });
            entries
                .into_iter()
                .all(|entry| state.shown(root, entry).is_some())
        })
        .collect()
}

fn load_live_privacy_state(root: &Path) -> LivePrivacyState {
    let mut hidden_keys = Vec::new();
    let mut hidden_damaged = false;
    let mut blocked_or_owner_person_keys = HashSet::new();

    let mut hidden_facets = BTreeSet::new();
    hidden_facets.insert("personal".to_owned());
    match observe_declared_facet_inventory(root) {
        Ok(inventory) => {
            if inventory
                .malformed
                .iter()
                .chain(inventory.unreadable.iter())
                .any(|fac| fac != "bluesky")
            {
                hidden_damaged = true;
            }
            for fac in inventory.enabled {
                if fac != "bluesky" {
                    hidden_facets.insert(fac);
                }
            }
        }
        Err(_) => {
            hidden_damaged = true;
        }
    }

    for fac in &hidden_facets {
        match facet_hidden_keys(root, fac) {
            Ok(keys) => {
                for owner_hidden in keys.owner_names() {
                    insert_name_and_first(&mut blocked_or_owner_person_keys, owner_hidden);
                }
                for hiding_entity in keys.entities() {
                    insert_name_and_first(&mut blocked_or_owner_person_keys, &hiding_entity.name);
                }
                hidden_keys.push(keys);
            }
            Err(_) => {
                hidden_damaged = true;
            }
        }
    }

    let mut owner_config_damaged = false;
    let mut owner_entity_id = String::new();
    match solstone_core_journal_config::read_journal_config(root) {
        Ok(cfg_read) => {
            if let Some(ident) = cfg_read
                .config
                .as_ref()
                .and_then(|cfg| cfg.get("identity"))
                .and_then(Value::as_object)
            {
                if let Some(eid) = ident.get("entity").and_then(Value::as_str) {
                    owner_entity_id = eid.trim().to_owned();
                }
                for key in ["name", "preferred"] {
                    if let Some(raw) = ident.get(key).and_then(Value::as_str) {
                        insert_name_and_first(&mut blocked_or_owner_person_keys, raw);
                    }
                }
                if let Some(aliases) = ident.get("aliases").and_then(Value::as_array) {
                    for alias in aliases.iter().filter_map(Value::as_str) {
                        insert_name_and_first(&mut blocked_or_owner_person_keys, alias);
                    }
                }
            }
        }
        Err(_) => {
            owner_config_damaged = true;
        }
    }

    let mut places_damaged = false;
    let mut hidden_or_work_places = HashSet::new();
    match PlaceStore::read_strict(root) {
        Ok(store) => {
            for place in &store.places {
                if place.hidden || place.alias == Some(PlaceAlias::Work) {
                    for raw in [place.name.as_deref(), place.owner_name().as_deref()]
                        .into_iter()
                        .flatten()
                    {
                        let trimmed = raw.trim();
                        if !trimmed.is_empty() {
                            hidden_or_work_places.insert(trimmed.to_lowercase());
                            if let Some(cl) = clean_location_label(trimmed) {
                                hidden_or_work_places.insert(cl.to_lowercase());
                            }
                        }
                    }
                }
            }
        }
        Err(_) => {
            places_damaged = true;
        }
    }

    let mut entities_damaged = false;
    let mut entities_by_id: HashMap<String, (String, JournalEntity)> = HashMap::new();
    let mut resolved: HashMap<String, String> = HashMap::new();
    let mut blocked_entity_keys = HashSet::new();
    let mut unique_live_person_by_word: HashMap<String, (String, String, String)> = HashMap::new();

    match live_journal_entities_with_malformed_check(root) {
        Ok((live_entities, has_malformed)) => {
            if has_malformed {
                entities_damaged = true;
            }
            for (folder, entity) in &live_entities {
                resolved.insert(entity.id.clone(), folder.clone());
            }

            let mut personal_attached_ids: HashSet<String> = HashSet::new();
            let mut personal_descs: HashMap<String, String> = HashMap::new();
            if let Ok(scoped_list) = list_scoped_facet_entities_tolerant_with_resolved_ids(
                root, "personal", false, false, &resolved,
            ) {
                for scoped in scoped_list {
                    personal_attached_ids.insert(scoped.entity_id.clone());
                    if let Some(fdesc) = scoped
                        .relationship
                        .get("description")
                        .and_then(Value::as_str)
                    {
                        let t = fdesc.trim();
                        if !t.is_empty() {
                            personal_descs.insert(scoped.entity_id, t.to_owned());
                        }
                    }
                }
            }

            let mut all_live_person_full_ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            let mut all_live_person_first_ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

            for (_, entity) in &live_entities {
                let name = entity
                    .value
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(entity.id.as_str())
                    .trim();
                let is_owner = entity.is_principal()
                    || (!owner_entity_id.is_empty() && entity.id == owner_entity_id);
                if entity.entity_type() == Some("Person")
                    && !entity.is_blocked()
                    && !is_owner
                    && !name.is_empty()
                {
                    let canon = name.to_lowercase();
                    all_live_person_full_ids
                        .entry(canon)
                        .or_default()
                        .insert(entity.id.clone());
                    if let Some(first) = name.split_whitespace().next() {
                        all_live_person_first_ids
                            .entry(first.to_lowercase())
                            .or_default()
                            .insert(entity.id.clone());
                    }
                }
            }

            for (folder, entity) in live_entities {
                let name = entity
                    .value
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(entity.id.as_str())
                    .trim()
                    .to_owned();
                let akas: Vec<String> = entity
                    .value
                    .get("aka")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                let etype = entity.entity_type().unwrap_or("");
                let is_hidden_entity = hidden_keys.iter().any(|keys| {
                    keys.is_hidden_typed(&name, Some(etype))
                        || keys.is_hidden_as_written(&entity.id, Some(etype))
                        || keys
                            .entities()
                            .iter()
                            .any(|hidden| hidden.id == entity.id || hidden.folder == folder)
                        || akas
                            .iter()
                            .any(|aka| keys.is_hidden_typed(aka, Some(etype)))
                });
                let is_owner = entity.is_principal()
                    || (!owner_entity_id.is_empty() && entity.id == owner_entity_id);

                if etype == "Person" && (entity.is_blocked() || is_owner || is_hidden_entity) {
                    insert_name_and_first(&mut blocked_or_owner_person_keys, &name);
                    for aka in &akas {
                        insert_name_and_first(&mut blocked_or_owner_person_keys, aka);
                    }
                } else if etype != "Person" && (entity.is_blocked() || is_hidden_entity) {
                    let low = name.to_lowercase();
                    if !low.is_empty() {
                        blocked_entity_keys.insert(low);
                    }
                    for aka in &akas {
                        let al = aka.to_lowercase();
                        if !al.is_empty() {
                            blocked_entity_keys.insert(al);
                        }
                    }
                } else if etype == "Person" && !name.is_empty() {
                    let has_personal_attach = personal_attached_ids.contains(&entity.id);
                    let mut combined_desc = entity
                        .value
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    if let Some(pdesc) = personal_descs.get(&entity.id) {
                        if !combined_desc.is_empty() {
                            combined_desc.push_str(" | ");
                        }
                        combined_desc.push_str(pdesc);
                    }
                    if !is_work_only_or_media_desc(&combined_desc, has_personal_attach) {
                        let canon = name.to_lowercase();
                        if all_live_person_full_ids
                            .get(&canon)
                            .is_some_and(|ids| ids.len() == 1)
                            && !blocked_or_owner_person_keys.contains(&canon)
                        {
                            let parts: Vec<&str> = name.split_whitespace().collect();
                            if parts.len() >= 2 {
                                unique_live_person_by_word.insert(
                                    canon.clone(),
                                    (entity.id.clone(), folder.clone(), name.clone()),
                                );
                                let first_raw = parts[0];
                                let first = first_raw.to_lowercase();
                                if has_personal_attach
                                    && all_live_person_first_ids
                                        .get(&first)
                                        .is_some_and(|ids| ids.len() == 1)
                                    && !blocked_or_owner_person_keys.contains(&first)
                                {
                                    unique_live_person_by_word.insert(
                                        first,
                                        (entity.id.clone(), folder.clone(), first_raw.to_owned()),
                                    );
                                }
                            } else if has_personal_attach
                                && all_live_person_first_ids
                                    .get(&canon)
                                    .is_some_and(|ids| ids.len() == 1)
                            {
                                unique_live_person_by_word.insert(
                                    canon.clone(),
                                    (entity.id.clone(), folder.clone(), name.clone()),
                                );
                            }
                        }
                    }
                }

                entities_by_id.insert(entity.id.clone(), (folder, entity));
            }
        }
        Err(_) => {
            entities_damaged = true;
        }
    }

    LivePrivacyState {
        hidden_keys,
        hidden_damaged,
        entities_damaged,
        owner_config_damaged,
        places_damaged,
        owner_entity_id,
        identity_map: EntityIdentityMap {
            resolved,
            losers: Vec::new(),
            places: entities_by_id
                .iter()
                .filter(|(_, (_, entity))| {
                    solstone_core_entity::entity_type_is_place(entity.entity_type())
                })
                .map(|(id, _)| id.clone())
                .collect(),
        },
        entities_by_id,
        blocked_or_owner_person_keys,
        blocked_entity_keys,
        hidden_or_work_places,
        unique_live_person_by_word,
    }
}

fn entity_is_hidden(folder: &str, entity: &JournalEntity, state: &LivePrivacyState) -> bool {
    if state.is_hidden_entity(&entity.id, folder, entity.entity_type()) {
        return true;
    }
    let etype = entity.entity_type();
    if let Some(name) = entity.value.get("name").and_then(Value::as_str)
        && state.is_hidden_typed(name, etype)
    {
        return true;
    }
    if let Some(akas) = entity.value.get("aka").and_then(Value::as_array)
        && akas
            .iter()
            .filter_map(Value::as_str)
            .any(|aka| state.is_hidden_typed(aka, etype))
    {
        return true;
    }
    false
}

fn resize_portrait_jpeg(raw_bytes: &[u8]) -> Option<Vec<u8>> {
    let img = image::load_from_memory(raw_bytes).ok()?;
    let w = img.width();
    let h = img.height();
    if w == 0 || h == 0 {
        return None;
    }
    let side = w.min(h);
    let x = (w - side) / 2;
    let y = (h - side) / 2;
    let cropped = img.crop_imm(x, y, side, side);
    let resized = cropped.resize_exact(PORTRAIT_PX, PORTRAIT_PX, FilterType::Lanczos3);
    let rgb = resized.to_rgb8();
    for &quality in JPEG_QUALITIES {
        let mut buf = Vec::with_capacity(4096);
        let mut cursor = Cursor::new(&mut buf);
        let mut encoder = JpegEncoder::new_with_quality(&mut cursor, quality);
        if encoder
            .encode(
                rgb.as_raw(),
                PORTRAIT_PX,
                PORTRAIT_PX,
                image::ExtendedColorType::Rgb8,
            )
            .is_ok()
            && !buf.is_empty()
            && buf.len() <= MAX_PHOTO_BYTES
        {
            return Some(buf);
        }
    }
    None
}

fn etag_matches(if_none_match: Option<&str>, etag: &str) -> bool {
    let Some(raw) = if_none_match else {
        return false;
    };
    raw.split(',')
        .map(str::trim)
        .any(|tag| tag == "*" || tag == etag || tag.strip_prefix("W/") == Some(etag))
}

pub(super) fn serve(root: &Path, if_none_match: Option<&str>) -> Result<Response> {
    let stored = read_stored_entries(root)?;
    let state = load_live_privacy_state(root);

    let mut wire_words: Vec<WireWord> = Vec::with_capacity(stored.len());
    let mut photo_folders: Vec<Option<String>> = Vec::with_capacity(stored.len());

    for entry in stored {
        if let Some((word, photo_folder)) = state.shown(root, entry) {
            wire_words.push(word);
            photo_folders.push(photo_folder);
        }
    }

    let placeholder_rev = "0".repeat(64);
    let mut total_bytes = serde_json::to_vec(&WireEnvelope {
        v: 1,
        rev: &placeholder_rev,
        words: &wire_words,
    })
    .map_err(|_| Failure::Unavailable)?
    .len();

    if total_bytes > MAX_RESPONSE_BYTES {
        return Err(Failure::Unavailable);
    }

    if faceprints::enabled(root).unwrap_or(false) {
        let mut attached_photos = 0usize;
        for (word, folder) in wire_words.iter_mut().zip(photo_folders.iter()) {
            if attached_photos >= MAX_PHOTOS {
                break;
            }
            let Some(folder) = folder.as_deref() else {
                continue;
            };
            let Ok(Some(raw_jpeg)) = faceprints::read_confirmed_photo_in_dir(root, folder) else {
                continue;
            };
            let Some(resized) = resize_portrait_jpeg(&raw_jpeg) else {
                continue;
            };
            let b64 = STANDARD.encode(&resized);
            // Serialized inline field is `,"photo":"<b64>"` (11 bytes + base64).
            let delta = 11 + b64.len();
            if total_bytes + delta > MAX_RESPONSE_BYTES {
                break;
            }
            word.photo = Some(b64);
            total_bytes += delta;
            attached_photos += 1;
        }
    }

    let words_bytes = serde_json::to_vec(&wire_words).map_err(|_| Failure::Unavailable)?;
    let rev = format!("{:x}", Sha256::digest(&words_bytes));
    let etag = format!("\"{rev}\"");
    let etag_val = HeaderValue::from_str(&etag).map_err(|_| Failure::Unavailable)?;
    let no_store = HeaderValue::from_static("no-store");

    if etag_matches(if_none_match, &etag) {
        return Ok((
            StatusCode::NOT_MODIFIED,
            [(header::CACHE_CONTROL, no_store), (header::ETAG, etag_val)],
        )
            .into_response());
    }

    let body = serde_json::to_vec(&WireEnvelope {
        v: 1,
        rev: &rev,
        words: &wire_words,
    })
    .map_err(|_| Failure::Unavailable)?;
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(Failure::Unavailable);
    }

    Ok((
        StatusCode::OK,
        [
            (header::CACHE_CONTROL, no_store),
            (header::ETAG, etag_val),
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            ),
        ],
        body,
    )
        .into_response())
}

#[cfg(test)]
pub(crate) fn serve_for_test(root: &Path, if_none_match: Option<&str>) -> Response {
    serve(root, if_none_match).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_polite_person_does_not_hide_live_non_person_glow_words() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        solstone_core_facets::create_facet(root, "personal", "Personal", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "ling_mu_san",
            &serde_json::json!({
                "id": "ling_mu_san",
                "name": "鈴木さん",
                "type": "Person",
                "blocked": true
            }),
            None,
        )
        .unwrap();
        let link = root.join("facets/personal/entities/ling_mu_san");
        std::fs::create_dir_all(&link).unwrap();
        std::fs::write(
            link.join("entity.json"),
            serde_json::json!({"entity_id": "ling_mu_san", "detached": true, "detached_by": "hide"})
                .to_string(),
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "ling_mu_co",
            &serde_json::json!({
                "id": "ling_mu_co",
                "name": "鈴木",
                "type": "Company"
            }),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "ling_mu_proj",
            &serde_json::json!({
                "id": "ling_mu_proj",
                "name": "鈴木",
                "type": "Project"
            }),
            None,
        )
        .unwrap();

        let state = load_live_privacy_state(root);
        assert!(
            !state.blocked_entity_keys.contains("鈴木"),
            "hidden Person(鈴木さん) must not mark live Company/Project(鈴木) blocked: {:?}",
            state.blocked_entity_keys
        );
        let proj = StoredEntry {
            word: "鈴木".to_owned(),
            kind: InternalKind::Project,
            display: "鈴木".to_owned(),
            entity_id: None,
        };
        assert!(
            state.shown(root, proj).is_some(),
            "Project glow word 鈴木 must remain visible despite hidden Person(鈴木さん)"
        );
        let place = StoredEntry {
            word: "鈴木".to_owned(),
            kind: InternalKind::Place,
            display: "鈴木".to_owned(),
            entity_id: None,
        };
        assert!(
            state.shown(root, place).is_some(),
            "Place glow word 鈴木 must remain visible despite hidden Person(鈴木さん)"
        );
        let person = StoredEntry {
            word: "鈴木".to_owned(),
            kind: InternalKind::Person,
            display: "鈴木".to_owned(),
            entity_id: None,
        };
        assert!(
            state.shown(root, person).is_none(),
            "Person glow word 鈴木 must still be hidden by hidden Person(鈴木さん)"
        );
    }
}
