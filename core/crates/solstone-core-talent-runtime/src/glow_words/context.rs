// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Deterministic, bounded daily context gatherer for the private Glow words
//! talent. Gathers today's human-meaningful evidence in priority order and
//! appends decayed previous words strictly as reference.

use std::cell::LazyCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};
use solstone_core_entity::hidden_names::{HiddenKeys, facet_hidden_keys};
use solstone_core_entity::private_words::is_hidden;
use solstone_core_entity::{JournalEntity, PrivateWords, is_placeholder_name};
use solstone_core_facets::activity_people::ActivityPeople;
use solstone_core_facets::{
    ActivityRecord, ExperienceRecord, activity_value_truthy, calendar_on_day, leave_out_removed,
    list_scoped_facet_entities_tolerant_with_resolved_ids, load_activity_records_readable,
    load_experiences, observe_declared_facet_inventory,
};
use solstone_core_format::content::{is_body_record, is_strava_reading};
use solstone_core_location::body_records::{ComposedBody, Face, day_faces, face_still_there};
use solstone_core_location::day::Entry as LocationEntry;
use solstone_core_location::glow::{clean_location_label, excluded, excluded_keys, excluded_names};
use solstone_core_location::places::PlaceStore;
use solstone_core_location::projection::{Reach, hidden_reach};
use solstone_core_segment::{effective_activity_stream, list_segments, owner_deleted};

use super::decay::{
    GENERIC_STOPWORDS, HARD_SYSTEM_TOKENS, PRUNE_FLOOR, UNPEACEFUL_SUBTOKENS, WordKind,
    WordsLedger, decay_score, is_hard_system_token, is_owner_self_name, is_retail_chain_phrase,
    is_valid_wire_word, levenshtein,
};

pub const MAX_CONTEXT_BYTES: usize = 24_000;

const OPS_ACTIVITY_TYPES: &[&str] = &["terminal", "ai_conversation", "coding", "email"];
const MEDIA_BROWSE_ACTIVITY_TYPES: &[&str] = &["browsing", "video", "gaming", "media"];

static MEDIA_PUBLIC_ENTITY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(fictional|role-?play(?:ing)?|storyline|character|protagonist|antagonist|contestant|cast member|reality tv|reality show|dating show|tv show|television|tv series|episode|actor|actress|comedian|celebrity|influencer|youtuber|streamer|podcast host|quarterback|wide receiver|running back|linebacker|football|nfl|nba|mlb|nhl|athlete|sports team|hall of fame|game broadcast|college football|politician|president|senator|governor|congress(?:man|woman)?|political commentator|news anchor|journalist|radio show|live radio|repost)\b",
    )
    .expect("valid media entity regex")
});

static WORK_NONPERSONAL_ORG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(institutional investor|venture capital|startup accelerator|vc firm|software defect|hardware device|smartwatch|project management|cloud provider|api service|payment processor|retail store|grocery chain|e-commerce|airline|career website|sponsorship|social media platform|healthcare provider)\b",
    )
    .expect("valid work org regex")
});

static WORK_ONLY_PERSON_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(recruiting|pr review|board member|customer support|investor pitch|investment call|institutional investor|venture capital|startup accelerator|vc firm|professional acquaintance)\b",
    )
    .expect("valid work person regex")
});

static TV_MEDIA_ACTIVITY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(television show|tv show|tv series|movie or tv|reality tv|reality show|dating show|game show|sitcom|trailer|trailers|episode|season finale|series finale|livestream|live stream|video footage|media recording|listened to a recording|listening to a recording|watched a|watching a|sports broadcast|radio broadcast|live radio show|news clips?|netflix|hulu|disney\+|hbo|prime video|streaming service|youtube|twitch|video thumbnails?|podcast episode|contestant|nfl|nba|mlb|nhl|football game|football player|college football|quarterback|touchdown|playoffs?|social media repost|online feed|browsing reddit|chatgpt|cartel|robbery|standoff|homicide|murder|shooting)\b",
    )
    .expect("valid tv/media activity regex")
});

static OPS_STRESS_ACTIVITY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(dashboard review|tmux|terminal|troubleshooting|invoice|payroll|reimbursement|burn rate|project management|database architecture|pr reviews?|recruiting|investor pitch|pitch deck|sponsorship|app approval|contractor coordination|flight rescheduling|hospital|surgery|customer support|scheduling conflict|hoa|violations?|incarceration|lawsuit|custody|missing person|sales receipt|work order|roadside assistance|car accident|online receipt|to your cart|checkout|hcaptcha|shopping list|grocery list|unknown person|no specific conversation partners)\b",
    )
    .expect("valid ops/stress activity regex")
});

static STREET_SUFFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(court|street|ave|blvd|road)\b").expect("street regex"));

static NON_WARM_PLACE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(locator|therapy|inc\.?|llc|corp|clinic|wellness|shop|store|mart|walmart|target|costco|gas|airport|terminal|hotel|office|coworking|accelerator|court|street|ave|blvd|road|micro center|best buy|apple store|home depot|staples|fedex|ups store)\b",
    )
    .expect("non-warm place regex")
});

static NUMERIC_TELEMETRY_STRIP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b\d+(?:[.,:]\d+)?\s*(?:k|km|mi|miles|m|min|mins|minutes|hr|hrs|hours|bpm|kcal|cal|steps|%|lb|lbs|ms)?\b",
    )
    .expect("numeric telemetry regex")
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnerContext {
    pub display_name: String,
    pub owner_entity_id: String,
    pub owner_names: BTreeSet<String>,
    pub owner_first_names: BTreeSet<String>,
}

impl OwnerContext {
    #[must_use]
    pub fn load(journal: &Path) -> Self {
        let cfg = solstone_core_journal_config::read_journal_config(journal)
            .ok()
            .and_then(|read| read.config)
            .unwrap_or_default();
        let ident = cfg.get("identity").and_then(Value::as_object);
        let cfg_name = ident
            .and_then(|o| o.get("name"))
            .and_then(Value::as_str)
            .and_then(|raw| solstone_core_journal_config::validate_owner_name(raw).ok());
        let cfg_preferred = ident
            .and_then(|o| o.get("preferred"))
            .and_then(Value::as_str)
            .and_then(|raw| solstone_core_journal_config::validate_owner_name(raw).ok());
        let cfg_entity = ident
            .and_then(|o| o.get("entity"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);

        let mut owner_names = BTreeSet::new();
        let mut owner_first_names = BTreeSet::new();
        let mut owner_entity_id = cfg_entity.unwrap_or_default();
        let mut principal_name: Option<String> = None;

        if let Ok((entities, _)) =
            solstone_core_entity::live_journal_entities_with_malformed_check(journal)
        {
            let principals: Vec<&solstone_core_entity::JournalEntity> = entities
                .iter()
                .map(|(_, e)| e)
                .filter(|e| e.is_principal())
                .collect();
            if principals.len() == 1 && solstone_core_entity::is_admissible_person(principals[0]) {
                principal_name = principals[0]
                    .value
                    .get("name")
                    .and_then(Value::as_str)
                    .and_then(|raw| solstone_core_journal_config::validate_owner_name(raw).ok());
                if owner_entity_id.is_empty() {
                    owner_entity_id = principals[0].id.clone();
                }
            }
            for entity in principals {
                if owner_entity_id.is_empty() {
                    owner_entity_id = entity.id.clone();
                }
                if let Some(name) = entity.value.get("name").and_then(Value::as_str) {
                    let low = name.trim().to_lowercase();
                    if !low.is_empty() {
                        owner_names.insert(low.clone());
                        if let Some(first) = low.split_whitespace().next() {
                            owner_names.insert(first.to_owned());
                        }
                    }
                }
                if let Some(akas) = entity.value.get("aka").and_then(Value::as_array) {
                    for aka in akas.iter().filter_map(Value::as_str) {
                        let low = aka.trim().to_lowercase();
                        if !low.is_empty() {
                            owner_names.insert(low);
                        }
                    }
                }
            }
        }

        let full_name = cfg_name
            .or(principal_name)
            .or_else(|| cfg_preferred.clone())
            .unwrap_or_default();
        let preferred = cfg_preferred
            .or_else(|| {
                full_name
                    .split_whitespace()
                    .next()
                    .and_then(|raw| solstone_core_journal_config::validate_owner_name(raw).ok())
            })
            .or_else(|| (!full_name.is_empty()).then(|| full_name.clone()))
            .unwrap_or_default();

        for raw in [full_name.as_str(), preferred.as_str()] {
            let low = raw.trim().to_lowercase();
            if !low.is_empty() && low != "owner" {
                owner_names.insert(low);
            }
        }
        if let Some(first) = full_name.split_whitespace().next() {
            let low = first.trim().to_lowercase();
            if !low.is_empty() && low != "owner" {
                owner_names.insert(low);
            }
        }
        if let Some(extra) = ident
            .and_then(|o| o.get("aliases"))
            .and_then(Value::as_array)
        {
            for item in extra.iter().filter_map(Value::as_str) {
                let low = item.trim().to_lowercase();
                if !low.is_empty() && low != "owner" {
                    owner_names.insert(low);
                }
            }
        }

        for candidate in [preferred.as_str(), full_name.as_str()] {
            if let Some(first) = candidate.split_whitespace().next() {
                let low = first.trim().to_lowercase();
                if low != "owner" && low.chars().count() >= 5 {
                    owner_first_names.insert(low);
                }
            }
        }
        for name in &owner_names {
            if !name.contains(' ') && name.chars().count() >= 5 {
                owner_first_names.insert(name.clone());
            }
        }

        Self {
            display_name: full_name,
            owner_entity_id,
            owner_names,
            owner_first_names,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntityCatalog {
    pub alias_map: BTreeMap<String, String>,
    pub rev_aliases: BTreeMap<String, BTreeSet<String>>,
    pub person_descs: BTreeMap<String, (String, String)>,
    pub personal_circle: BTreeSet<String>,
    pub distinct_other_persons: BTreeSet<String>,
    pub blocked_entities: BTreeSet<String>,
    pub ambiguous_first_names: BTreeSet<String>,
    pub hidden_keys: Vec<HiddenKeys>,
    /// The ids of the people and things that are blocked, or that a facet hides.
    pub hidden_ids: BTreeSet<String>,
    /// Names no word may be or have in it.
    pub private: PrivateWords,
    /// More of them, for one day: what its activities call people who are kept
    /// out of sight. See [`DayContext::private`].
    pub private_that_day: PrivateWords,
    /// Hidden names, a facet, the entities, the places or the settings can't be
    /// read, so nothing says what else is private.
    pub unreadable: bool,
    pub hidden_or_work_places: BTreeSet<String>,
    /// Uniquely bound eligible personal `Person` entities: normalized lowercase
    /// word (full name or unambiguous personal first name) -> `(entity_id, display)`.
    pub unique_person_entities: BTreeMap<String, (String, String)>,
    /// Eligible personal `Project` entities: normalized lowercase name -> `(display, short_desc)`.
    pub personal_projects: BTreeMap<String, (String, String)>,
    /// Canonical display casing for eligible non-person entities and named places.
    pub entity_display_names: BTreeMap<String, String>,
}

impl EntityCatalog {
    #[must_use]
    pub(crate) fn is_hidden_name_typed(&self, name: &str, entity_type: Option<&str>) -> bool {
        self.hidden_keys
            .iter()
            .any(|keys| keys.is_hidden_typed(name, entity_type))
    }

    #[must_use]
    pub(crate) fn is_hidden_name_without_polite(&self, name: &str) -> bool {
        self.hidden_keys
            .iter()
            .any(|keys| keys.is_hidden_without_polite(name))
    }

    /// Whether the word is already known to be of one person who is shown. It stays
    /// theirs when someone with that first name is hidden.
    #[must_use]
    pub(crate) fn is_of_someone_shown(&self, entry: &super::decay::LedgerEntry) -> bool {
        entry.kind == WordKind::Person
            && entry.entity_id.is_some()
            && (self.unique_person_entities.get(&entry.word)).map(|(id, _)| id)
                == entry.entity_id.as_ref()
    }

    /// Whether `word` would show someone or something kept out of sight.
    #[must_use]
    pub(crate) fn is_private(&self, word: &str, kind: WordKind) -> bool {
        let refuses = |private: &PrivateWords| match kind {
            WordKind::Person => private.refuses_person(word),
            WordKind::Place => private.refuses_place(word),
            WordKind::Theme | WordKind::Moment | WordKind::Project | WordKind::Health => {
                private.refuses_thing(word)
            }
        };
        (kind == WordKind::Place && self.hidden_or_work_places.contains(word))
            || refuses(&self.private)
            || refuses(&self.private_that_day)
    }

    /// The catalog for the words of one day.
    #[must_use]
    pub(crate) fn on_day(&self, private: &PrivateWords) -> Self {
        Self {
            private_that_day: private.clone(),
            ..self.clone()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayContext {
    pub full_context: String,
    pub today_text: String,
    pub has_today_content: bool,
    pub day_ambig: BTreeSet<String>,
    /// What the day's activities call people who are kept out of sight, and what
    /// those of the days a word was learned do. An activity can have a name for
    /// someone that the journal doesn't, and what is written about the day uses it
    /// too.
    pub private: PrivateWords,
}

/// The names `acts` have for people who are kept out of sight, as each of them
/// says by the id beside the name.
fn names_of_people_out_of_sight<'a>(
    acts: impl IntoIterator<Item = &'a (String, ActivityRecord)>,
    is_out_of_sight: impl Fn(&str, &ActivityRecord) -> bool,
) -> PrivateWords {
    let mut people = Vec::new();
    for (facet, act) in acts {
        let participation = act.get("participation").and_then(Value::as_array);
        for person in participation
            .into_iter()
            .flatten()
            .filter_map(Value::as_object)
        {
            let name = act_str(person, "name");
            if !is_placeholder_name(name) && is_out_of_sight(facet, person) {
                let id = act_str(person, "entity_id").to_owned();
                let value = json!({"id": id, "name": name, "type": "Person", "blocked": true});
                people.push((id.clone(), JournalEntity { id, value }));
            }
        }
    }
    PrivateWords::of_entities(&[], &people, "")
}

fn truncate_chars_ellipsis(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_owned();
    }
    let keep = max_chars.saturating_sub(3);
    let cut = trimmed
        .char_indices()
        .nth(keep)
        .map_or(trimmed.len(), |(idx, _)| idx);
    format!("{}...", trimmed[..cut].trim_end())
}

fn is_safe_typo_alias(alias: &str, canon: &str, etype: &str) -> bool {
    if etype == "Person" {
        return false;
    }
    let a = alias.trim().to_lowercase();
    let c = canon.trim().to_lowercase();
    if a.is_empty() || c.is_empty() || a == c || a.chars().count() < 4 || c.chars().count() < 4 {
        return false;
    }
    if a.starts_with('_') || a.contains("duplicate") || a.contains('.') || a.contains('/') {
        return false;
    }
    let a_ns = a.replace(' ', "");
    let c_ns = c.replace(' ', "");
    if a_ns == c_ns {
        return true;
    }
    a.split_whitespace().count() == c.split_whitespace().count()
        && levenshtein(&a_ns, &c_ns) <= 2
        && a_ns.chars().take(2).eq(c_ns.chars().take(2))
}

pub(crate) fn unmuted_facets(journal: &Path) -> Vec<String> {
    match observe_declared_facet_inventory(journal) {
        Ok(inventory) => {
            if inventory
                .malformed
                .iter()
                .chain(inventory.unreadable.iter())
                .any(|fac| fac != "bluesky")
            {
                log::warn!("glow words: facet declaration unreadable");
            }
            inventory
                .enabled
                .into_iter()
                .filter(|fac| fac != "bluesky")
                .collect()
        }
        Err(_) => {
            log::warn!("glow words: facet list unreadable");
            Vec::new()
        }
    }
}

fn any_hidden_names_damaged(journal: &Path) -> bool {
    let inventory = match observe_declared_facet_inventory(journal) {
        Ok(inv) => inv,
        Err(_) => return true,
    };
    if inventory
        .malformed
        .iter()
        .chain(inventory.unreadable.iter())
        .any(|fac| fac != "bluesky")
    {
        return true;
    }
    let mut hidden_facets = BTreeSet::new();
    hidden_facets.insert("personal".to_owned());
    for facet in inventory.enabled {
        if facet != "bluesky" {
            hidden_facets.insert(facet);
        }
    }
    hidden_facets
        .iter()
        .any(|fac| facet_hidden_keys(journal, fac).is_err())
}

fn any_entities_damaged(journal: &Path) -> bool {
    match solstone_core_entity::live_journal_entities_with_malformed_check(journal) {
        Ok((_, has_malformed)) => has_malformed,
        Err(_) => true,
    }
}

/// Whether something that says what is private can't be read. Then no word is
/// learned or changed until it can be.
pub(crate) fn privacy_unreadable(journal: &Path) -> bool {
    solstone_core_journal_config::read_journal_config(journal).is_err()
        || any_hidden_names_damaged(journal)
        || any_entities_damaged(journal)
        || PlaceStore::read_strict(journal).is_err()
}

fn is_eligible_project_word(canon: &str, blocked: &BTreeSet<String>) -> bool {
    if !is_valid_wire_word(canon) {
        return false;
    }
    let words: Vec<&str> = canon.split_whitespace().collect();
    if words.is_empty() || words.len() > 2 {
        return false;
    }
    if HARD_SYSTEM_TOKENS.contains(&canon)
        || GENERIC_STOPWORDS.contains(&canon)
        || is_retail_chain_phrase(canon)
        || blocked.contains(canon)
    {
        return false;
    }
    !canon
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|t| !t.is_empty())
        .any(|tok| {
            HARD_SYSTEM_TOKENS.contains(&tok)
                || UNPEACEFUL_SUBTOKENS.contains(&tok)
                || blocked.contains(tok)
        })
}

pub fn load_entity_catalog(journal: &Path, owner: &OwnerContext) -> EntityCatalog {
    let mut catalog = EntityCatalog::default();
    if solstone_core_journal_config::read_journal_config(journal).is_err() {
        log::warn!("glow words: settings unreadable");
        catalog.unreadable = true;
    }
    let mut enabled_facets = Vec::new();
    let mut hidden_facets = BTreeSet::new();
    hidden_facets.insert("personal".to_owned());
    match observe_declared_facet_inventory(journal) {
        Ok(inventory) => {
            if inventory
                .malformed
                .iter()
                .chain(inventory.unreadable.iter())
                .any(|fac| fac != "bluesky")
            {
                log::warn!("glow words: facet declaration unreadable");
                catalog.unreadable = true;
            }
            for fac in inventory.enabled {
                if fac != "bluesky" {
                    hidden_facets.insert(fac.clone());
                    enabled_facets.push(fac);
                }
            }
        }
        Err(_) => {
            log::warn!("glow words: facet list unreadable");
            catalog.unreadable = true;
        }
    }
    for fac in &hidden_facets {
        match facet_hidden_keys(journal, fac) {
            Ok(keys) => catalog.hidden_keys.push(keys),
            Err(_) => {
                log::warn!("glow words: hidden names unreadable");
                catalog.unreadable = true;
            }
        }
    }

    let mut hidden_place_names = Vec::new();
    match PlaceStore::read_strict(journal) {
        Ok(store) => {
            catalog.hidden_or_work_places.extend(excluded_keys(&store));
            hidden_place_names.extend(excluded_names(&store));
            for place in &store.places {
                if !excluded(place)
                    && !place.dormant
                    && let Some(name) = place.name.as_deref()
                {
                    let trimmed = name.trim();
                    if !trimmed.is_empty() {
                        catalog
                            .entity_display_names
                            .entry(trimmed.to_lowercase())
                            .or_insert_with(|| trimmed.to_owned());
                        if let Some(cl) = clean_location_label(trimmed) {
                            catalog
                                .entity_display_names
                                .entry(cl.to_lowercase())
                                .or_insert(cl);
                        }
                    }
                }
            }
        }
        Err(_) => {
            log::warn!("glow words: places store unreadable");
            catalog.unreadable = true;
        }
    }

    let entities_with_folders =
        match solstone_core_entity::live_journal_entities_with_malformed_check(journal) {
            Ok((entities, has_malformed)) => {
                if has_malformed {
                    log::warn!("glow words: malformed entity identity detected");
                    catalog.unreadable = true;
                }
                entities
            }
            Err(_) => {
                log::warn!("glow words: entity catalog unreadable");
                catalog.unreadable = true;
                return catalog;
            }
        };

    let mut private = PrivateWords::of_entities(
        &catalog.hidden_keys,
        &entities_with_folders,
        &owner.owner_entity_id,
    );
    private.add_owner(owner.owner_names.iter().map(String::as_str));
    private.add_names(hidden_place_names.iter().map(String::as_str));
    catalog.private = private;

    let resolved_ids: HashMap<String, String> = entities_with_folders
        .iter()
        .map(|(folder, entity)| (entity.id.clone(), folder.clone()))
        .collect();

    let mut facet_descs_by_id: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut personal_attached_ids: BTreeSet<String> = BTreeSet::new();
    for fac in &enabled_facets {
        match list_scoped_facet_entities_tolerant_with_resolved_ids(
            journal,
            fac,
            false,
            false,
            &resolved_ids,
        ) {
            Ok(scoped_list) => {
                for scoped in scoped_list {
                    if fac == "personal" {
                        personal_attached_ids.insert(scoped.entity_id.clone());
                    }
                    if let Some(fdesc) = scoped
                        .relationship
                        .get("description")
                        .and_then(Value::as_str)
                    {
                        let t = fdesc.trim();
                        if !t.is_empty() {
                            facet_descs_by_id
                                .entry(scoped.entity_id)
                                .or_default()
                                .push((fac.clone(), t.to_owned()));
                        }
                    }
                }
            }
            Err(_) => {
                log::warn!("glow words: facet entity links unreadable");
            }
        }
    }

    struct EntityRecord {
        id: String,
        name: String,
        etype: String,
        canon: String,
        combined_desc: String,
        personal_desc: String,
        has_personal_attach: bool,
        is_blocked: bool,
        is_hidden: bool,
        is_principal: bool,
        akas: Vec<String>,
        richness: usize,
    }

    let mut entity_richness: BTreeMap<String, usize> = BTreeMap::new();
    let mut records = Vec::with_capacity(entities_with_folders.len());

    for (folder, entity) in entities_with_folders {
        let name = entity
            .value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(entity.id.as_str())
            .trim()
            .to_owned();
        if name.is_empty() {
            continue;
        }
        let etype = entity.entity_type().unwrap_or("").trim().to_owned();
        let canon = name.to_lowercase();
        let mut descs = Vec::new();
        if let Some(desc) = entity.value.get("description").and_then(Value::as_str) {
            let t = desc.trim();
            if !t.is_empty() {
                descs.push(t.to_owned());
            }
        }
        let has_personal_attach = personal_attached_ids.contains(&entity.id);
        let mut personal_desc = String::new();
        if let Some(fdescs) = facet_descs_by_id.get(&entity.id) {
            for (fac, t) in fdescs {
                descs.push(t.clone());
                if fac == "personal" && personal_desc.is_empty() {
                    personal_desc = t.clone();
                }
            }
        }
        let combined_desc = descs.join(" | ");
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
        let richness =
            combined_desc.len() + 20 * akas.len() + if has_personal_attach { 50 } else { 0 };
        let is_hidden = is_hidden(&catalog.hidden_keys, &folder, &entity);
        if is_hidden || entity.is_blocked() {
            catalog.hidden_ids.insert(entity.id.clone());
        }
        let entry = entity_richness.entry(canon.clone()).or_insert(0);
        *entry = (*entry).max(richness);

        records.push(EntityRecord {
            id: entity.id.clone(),
            name,
            etype,
            canon,
            combined_desc,
            personal_desc,
            has_personal_attach,
            is_blocked: entity.is_blocked(),
            is_hidden,
            is_principal: entity.is_principal(),
            akas,
            richness,
        });
    }

    // Collision denominator across ALL shown non-owner Person entities
    // (including work-only and media persons) so we never misbind a shared name.
    let mut all_live_person_full_ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut all_live_person_first_ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for rec in &records {
        let is_owner_entity = rec.is_principal
            || (!owner.owner_entity_id.is_empty() && rec.id == owner.owner_entity_id);
        if rec.etype == "Person" && !rec.is_blocked && !rec.is_hidden && !is_owner_entity {
            all_live_person_full_ids
                .entry(rec.canon.clone())
                .or_default()
                .insert(rec.id.clone());
            if let Some(first) = rec.name.split_whitespace().next() {
                all_live_person_first_ids
                    .entry(first.to_lowercase())
                    .or_default()
                    .insert(rec.id.clone());
            }
        }
    }

    let mut first_name_fulls: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    struct BindablePerson {
        id: String,
        name: String,
        canon: String,
        has_personal_attach: bool,
    }
    let mut bindable_persons: Vec<BindablePerson> = Vec::new();
    let mut candidate_projects: Vec<(String, String, String)> = Vec::new();

    for rec in records {
        let is_media = MEDIA_PUBLIC_ENTITY_RE.is_match(&rec.combined_desc);
        let is_work_org =
            rec.etype != "Person" && WORK_NONPERSONAL_ORG_RE.is_match(&rec.combined_desc);
        let is_work_only_person = rec.etype == "Person"
            && !rec.has_personal_attach
            && WORK_ONLY_PERSON_RE.is_match(&rec.combined_desc);

        if rec.is_blocked || rec.is_hidden || is_media || is_work_org || is_work_only_person {
            catalog.blocked_entities.insert(rec.canon);
            for aka in rec.akas {
                let al = aka.to_lowercase();
                if al.chars().count() >= 3 {
                    catalog.blocked_entities.insert(al);
                }
            }
            continue;
        }

        let is_owner_entity = rec.is_principal
            || (!owner.owner_entity_id.is_empty() && rec.id == owner.owner_entity_id);
        if rec.etype == "Person" && !is_owner_entity {
            if !owner.owner_names.contains(&rec.canon) {
                catalog.distinct_other_persons.insert(rec.canon.clone());
            }
            if let Some(first) = rec.canon.split_whitespace().next()
                && first.chars().count() >= 3
                && !owner.owner_names.contains(first)
            {
                catalog.distinct_other_persons.insert(first.to_owned());
            }
            for aka in &rec.akas {
                let al = aka.to_lowercase();
                if al.chars().count() >= 3 && !owner.owner_names.contains(&al) {
                    catalog.distinct_other_persons.insert(al);
                }
            }
        }

        for aka in &rec.akas {
            let al = aka.to_lowercase();
            let aka_richness = entity_richness.get(&al).copied().unwrap_or(0);
            if is_safe_typo_alias(&al, &rec.canon, &rec.etype) && rec.richness > aka_richness {
                catalog.alias_map.insert(al, rec.canon.clone());
            }
        }

        if rec.etype == "Person" && !is_owner_entity {
            let short_src = if !rec.personal_desc.is_empty() {
                rec.personal_desc.as_str()
            } else {
                rec.combined_desc.as_str()
            };
            let short_desc = truncate_chars_ellipsis(short_src, 130);
            catalog
                .person_descs
                .insert(rec.canon.clone(), (rec.name.clone(), short_desc.clone()));
            let parts: Vec<&str> = rec.name.split_whitespace().collect();
            if rec.has_personal_attach {
                catalog.personal_circle.insert(rec.canon.clone());
                if parts.len() >= 2 {
                    let first = parts[0].to_lowercase();
                    catalog.personal_circle.insert(first.clone());
                    first_name_fulls
                        .entry(first)
                        .or_default()
                        .insert(rec.canon.clone());
                }
            }
            if parts.len() >= 2 {
                let first = parts[0].to_lowercase();
                catalog
                    .person_descs
                    .entry(first)
                    .or_insert_with(|| (rec.name.clone(), short_desc));
            }
            bindable_persons.push(BindablePerson {
                id: rec.id,
                name: rec.name,
                canon: rec.canon,
                has_personal_attach: rec.has_personal_attach,
            });
        } else if rec.etype == "Project"
            && rec.has_personal_attach
            && !OPS_STRESS_ACTIVITY_RE.is_match(&rec.combined_desc)
        {
            let short_src = if !rec.personal_desc.is_empty() {
                rec.personal_desc.as_str()
            } else {
                rec.combined_desc.as_str()
            };
            let short_desc = truncate_chars_ellipsis(short_src, 130);
            candidate_projects.push((rec.canon, rec.name, short_desc));
        } else if rec.etype == "Place" {
            catalog
                .entity_display_names
                .entry(rec.canon)
                .or_insert(rec.name);
        }
    }

    for (first, fulls) in first_name_fulls {
        if fulls.len() >= 2 {
            catalog.ambiguous_first_names.insert(first);
        }
    }
    for first in &catalog.ambiguous_first_names {
        catalog.person_descs.remove(first);
    }

    for person in bindable_persons {
        if all_live_person_full_ids
            .get(&person.canon)
            .is_some_and(|ids| ids.len() == 1)
            && !is_owner_self_name(&person.canon, owner, &catalog.distinct_other_persons)
        {
            let parts: Vec<&str> = person.name.split_whitespace().collect();
            if parts.len() >= 2 {
                catalog.unique_person_entities.insert(
                    person.canon.clone(),
                    (person.id.clone(), person.name.clone()),
                );
                let first_raw = parts[0];
                let first = first_raw.to_lowercase();
                if person.has_personal_attach
                    && all_live_person_first_ids
                        .get(&first)
                        .is_some_and(|ids| ids.len() == 1)
                    && !catalog.ambiguous_first_names.contains(&first)
                    && !is_owner_self_name(&first, owner, &catalog.distinct_other_persons)
                {
                    catalog
                        .unique_person_entities
                        .insert(first, (person.id.clone(), first_raw.to_owned()));
                }
            } else if person.has_personal_attach
                && all_live_person_first_ids
                    .get(&person.canon)
                    .is_some_and(|ids| ids.len() == 1)
            {
                catalog.unique_person_entities.insert(
                    person.canon.clone(),
                    (person.id.clone(), person.name.clone()),
                );
            }
        }
    }

    for (canon, name, short_desc) in candidate_projects {
        if is_eligible_project_word(&canon, &catalog.blocked_entities) {
            catalog
                .personal_projects
                .insert(canon.clone(), (name.clone(), short_desc));
            catalog.entity_display_names.insert(canon, name);
        }
    }

    for (al, canon) in &catalog.alias_map {
        catalog
            .rev_aliases
            .entry(canon.clone())
            .or_default()
            .insert(al.clone());
    }

    catalog
}

fn strip_glow_chunk_prefix(content: &str) -> &str {
    if let Some(rest) = content.strip_prefix("[glow ")
        && let Some((_, body)) = rest.split_once("] ")
    {
        return body.trim();
    }
    content.trim()
}

fn gather_glow_lines(journal: &Path, day: &str) -> Vec<String> {
    let segments = match list_segments(journal, day) {
        Ok(segs) => segs,
        Err(_) => {
            log::warn!("glow words: chronicle segments unreadable");
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for segment in segments {
        if owner_deleted(segment.path()).unwrap_or(true) {
            continue;
        }
        let Some(chunks) = solstone_core_segment::glow::chunks(segment.path()) else {
            continue;
        };
        for chunk in chunks {
            let body = strip_glow_chunk_prefix(&chunk.content);
            if body.is_empty() {
                continue;
            }
            let clipped = truncate_chars_ellipsis(body, 300);
            if seen.insert(clipped.to_lowercase()) {
                out.push(format!("- {clipped}"));
                if out.len() >= 8 {
                    return out;
                }
            }
        }
    }
    out
}

fn format_body_face(face: &Face) -> Option<String> {
    if face.hidden || !face_still_there(face) {
        return None;
    }
    let row = face
        .anchor
        .row()
        .or_else(|| face.members.iter().find_map(ComposedBody::row))?;
    let activity = face.anchor.activity.to_lowercase();
    let raw_label = face
        .anchor
        .owner
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| row.label.trim());
    let label_lower = raw_label.to_lowercase();

    let mut cues = label_lower.clone();
    for w in &row.words {
        cues.push(' ');
        cues.push_str(&w.to_lowercase());
    }
    for (k, v) in &row.values {
        cues.push(' ');
        cues.push_str(&k.to_lowercase());
        cues.push(' ');
        cues.push_str(&v.to_lowercase());
    }

    let phrase = if activity == "sleep" || label_lower.contains("sleep") {
        if cues.contains("deep") {
            "deep sleep".to_owned()
        } else {
            "restful sleep".to_owned()
        }
    } else if activity == "mindfulness"
        || label_lower.contains("mindful")
        || label_lower.contains("meditat")
        || label_lower.contains("breath")
    {
        if label_lower.contains("meditat") {
            "meditation".to_owned()
        } else if label_lower.contains("breath") {
            "breathwork".to_owned()
        } else {
            "mindfulness".to_owned()
        }
    } else if activity == "workout"
        || [
            "run", "walk", "yoga", "hike", "bike", "cycling", "swim", "stretch", "strength",
            "pilates", "climb", "ski", "row",
        ]
        .iter()
        .any(|kw| label_lower.contains(kw))
    {
        let stripped = NUMERIC_TELEMETRY_STRIP_RE.replace_all(raw_label, "");
        let toks: Vec<String> = stripped
            .split(|c: char| !c.is_alphabetic())
            .filter(|t| !t.is_empty())
            .map(str::to_lowercase)
            .collect();
        if toks.is_empty() {
            "workout".to_owned()
        } else if toks.len() > 2 {
            toks[toks.len() - 2..].join(" ")
        } else {
            toks.join(" ")
        }
    } else if label_lower.contains("step") {
        "active walk".to_owned()
    } else if label_lower.contains("recovery") || label_lower.contains("rest") {
        "recovery".to_owned()
    } else {
        let stripped = NUMERIC_TELEMETRY_STRIP_RE.replace_all(raw_label, "");
        let toks: Vec<String> = stripped
            .split(|c: char| !c.is_alphabetic())
            .filter(|t| !t.is_empty())
            .map(str::to_lowercase)
            .take(2)
            .collect();
        if toks.is_empty() {
            return None;
        }
        toks.join(" ")
    };

    if phrase.is_empty() || phrase.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(phrase)
}

fn gather_body_lines(journal: &Path, day: &str) -> Vec<String> {
    let faces = match day_faces(journal, day) {
        Ok(faces) => faces,
        Err(_) => {
            log::warn!("glow words: body records unreadable");
            return Vec::new();
        }
    };
    let mut lines = Vec::new();
    let mut seen = BTreeSet::new();
    for face in &faces {
        if let Some(phrase) = format_body_face(face)
            && seen.insert(phrase.clone())
        {
            lines.push(format!("- {phrase}"));
            if lines.len() >= 16 {
                break;
            }
        }
    }
    lines
}

fn gather_calendar_lines(journal: &Path, day: &str) -> Vec<String> {
    let events = calendar_on_day(journal, day);
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for event in events {
        let title = event.title.trim();
        if title.is_empty()
            || OPS_STRESS_ACTIVITY_RE.is_match(title)
            || TV_MEDIA_ACTIVITY_RE.is_match(title)
        {
            continue;
        }
        if seen.insert(title.to_lowercase()) {
            out.push(format!("- {}", truncate_chars_ellipsis(title, 120)));
            if out.len() >= 10 {
                break;
            }
        }
    }
    out
}

pub(crate) fn gather_fallback_location_places(
    journal: &Path,
    day: &str,
    blocked: &BTreeSet<String>,
) -> Vec<String> {
    let store = match PlaceStore::read_strict(journal) {
        Ok(store) => store,
        Err(_) => {
            log::warn!("glow words: places store unreadable");
            return Vec::new();
        }
    };
    let day_loc = match solstone_core_location::read_journal_day(journal, day, &store) {
        Ok(loc) => loc,
        Err(_) => {
            log::warn!("glow words: location records unreadable");
            return Vec::new();
        }
    };
    // Three places at most, and none for a device that didn't come along.
    let entries: Vec<LocationEntry> = (day_loc.entries.iter())
        .filter(|entry| !solstone_core_location::left_behind(&day_loc, entry))
        .cloned()
        .collect();
    extract_fallback_location_places(&entries, &store, blocked)
}

pub(crate) fn extract_fallback_location_places(
    entries: &[LocationEntry],
    store: &PlaceStore,
    blocked: &BTreeSet<String>,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();

    let mut consider = |raw: &str| {
        if out.len() >= 3 {
            return;
        }
        let Some(cl) = clean_location_label(raw) else {
            return;
        };
        let low = cl.to_lowercase();
        if seen.contains(&low)
            || blocked.contains(&low)
            || is_hard_system_token(&low)
            || is_retail_chain_phrase(&low)
            || NON_WARM_PLACE_RE.is_match(&cl)
        {
            return;
        }
        seen.insert(low);
        out.push(cl);
    };

    for entry in entries {
        if hidden_reach(store, entry) != Reach::Clear {
            continue;
        }
        match entry {
            LocationEntry::Stay {
                area, place, point, ..
            }
            | LocationEntry::Visit {
                area, place, point, ..
            } => {
                if let Some(owner_place) = store.known_place(point) {
                    if excluded(owner_place) {
                        continue;
                    }
                    if !owner_place.dormant
                        && let Some(owner_name) = &owner_place.name
                    {
                        consider(owner_name);
                    }
                }
                if let Some(stop) = place
                    && let Some(at) = &stop.at
                    && at.layer != "airport"
                {
                    consider(&at.name);
                }
                if let Some(within) = &area.within {
                    if let Some(nb) = &within.neighbourhood {
                        consider(nb);
                    }
                    if let Some(loc) = &within.locality {
                        consider(loc);
                    }
                }
                if let Some(town) = &area.town {
                    consider(&town.name);
                }
            }
            LocationEntry::Readings { area, .. } => {
                if let Some(within) = &area.within
                    && let Some(loc) = &within.locality
                {
                    consider(loc);
                }
                if let Some(town) = &area.town {
                    consider(&town.name);
                }
            }
            LocationEntry::Unreadable { .. } => {}
        }
    }
    out
}

fn act_str<'a>(record: &'a ActivityRecord, key: &str) -> &'a str {
    record
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
}

fn act_bool(record: &ActivityRecord, key: &str) -> bool {
    record.get(key).is_some_and(activity_value_truthy)
}

fn resolved_activity_stream(journal: &Path, day: &str, record: &ActivityRecord) -> String {
    effective_activity_stream(journal, day, record)
        .or_else(|| {
            record
                .get("stream")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .unwrap_or("_default")
        .to_owned()
}

fn normalized_ref_stream(stream: &str) -> &str {
    let trimmed = stream.trim();
    if trimmed.is_empty() {
        "_default"
    } else {
        trimmed
    }
}

fn is_ops_activity(record: &ActivityRecord) -> bool {
    let stream = act_str(record, "stream");
    let activity = act_str(record, "activity");
    stream.contains("tmux")
        || stream == "mcp.agent"
        || stream.contains("bluesky")
        || OPS_ACTIVITY_TYPES.contains(&activity)
}

fn is_media_or_browse_activity(record: &ActivityRecord) -> bool {
    let stream = act_str(record, "stream");
    let activity = act_str(record, "activity");
    let desc = {
        let d = act_str(record, "description");
        if d.is_empty() {
            act_str(record, "title")
        } else {
            d
        }
    };
    act_bool(record, "playback")
        || MEDIA_BROWSE_ACTIVITY_TYPES.contains(&activity)
        || stream.ends_with("_browser")
        || TV_MEDIA_ACTIVITY_RE.is_match(desc)
}

#[allow(clippy::too_many_arguments)]
fn compose_sections(
    iso_day: &str,
    glow_lines: &[String],
    exps: &[String],
    body_lines: &[String],
    cal_events: &[String],
    photo_lines: &[String],
    personal_live: &[String],
    creative_moments: &[String],
    project_lines: &[String],
    all_places: &[String],
    people_lines: &[String],
    active_lines: &[String],
    fading_lines: &[String],
) -> (String, String, bool) {
    let mut today_sections = vec![format!("# Today's Journal Context ({iso_day})")];
    if !glow_lines.is_empty() {
        today_sections.push(format!(
            "## Today's Glow Captures (Highest Priority)\n{}",
            glow_lines.join("\n")
        ));
    }
    if !exps.is_empty() {
        today_sections.push(format!("## Today's Lived Experiences\n{}", exps.join("\n")));
    }
    if !body_lines.is_empty() {
        today_sections.push(format!(
            "## Body & Health Rhythms Today\n{}",
            body_lines.join("\n")
        ));
    }
    if !cal_events.is_empty() {
        today_sections.push(format!("## Today's Calendar\n{}", cal_events.join("\n")));
    }
    if !photo_lines.is_empty() {
        today_sections.push(format!(
            "## Photos Captured Today\n{}",
            photo_lines.join("\n")
        ));
    }
    if !personal_live.is_empty() {
        today_sections.push(format!(
            "## Personal Conversations & Moments Today\n{}",
            personal_live.join("\n")
        ));
    }
    if !creative_moments.is_empty() {
        today_sections.push(format!(
            "## Creative & Community Moments Today\n{}",
            creative_moments.join("\n")
        ));
    }
    if !project_lines.is_empty() {
        today_sections.push(format!(
            "## Projects Alive Today\n{}",
            project_lines.join("\n")
        ));
    }
    if !all_places.is_empty() {
        today_sections.push(format!(
            "## Places Visited Today\n{}",
            all_places.join(", ")
        ));
    }
    if !people_lines.is_empty() {
        today_sections.push(format!(
            "## People in Today's Interactions\n{}",
            people_lines.join("\n")
        ));
    }

    let has_today_content = today_sections.len() > 1;
    let today_text = today_sections.join("\n\n");

    let prev_block = if !active_lines.is_empty() || !fading_lines.is_empty() {
        let mut s = String::from(
            "## Reference: Previous Glow Words (decayed to today — do NOT repeat unless present above)\n",
        );
        if !active_lines.is_empty() {
            s.push_str("Active: ");
            s.push_str(&active_lines.join("; "));
            s.push('\n');
        }
        if !fading_lines.is_empty() {
            s.push_str("Fading: ");
            s.push_str(&fading_lines.join("; "));
            s.push('\n');
        }
        s.trim_end().to_owned()
    } else {
        String::from("## Reference: Previous Glow Words\n(none yet — first day)")
    };

    let full_ctx = format!("{today_text}\n\n{prev_block}");
    (full_ctx, today_text, has_today_content)
}

pub fn gather_day_context(
    journal: &Path,
    day: &str,
    ledger: &WordsLedger,
    catalog: &EntityCatalog,
    owner: &OwnerContext,
) -> DayContext {
    let iso_day = if day.len() == 8 && day.is_ascii() {
        format!("{}-{}-{}", &day[0..4], &day[4..6], &day[6..8])
    } else {
        day.to_owned()
    };

    let glow_lines = gather_glow_lines(journal, day);
    let body_lines = gather_body_lines(journal, day);
    let mut cal_events = gather_calendar_lines(journal, day);

    let facets = unmuted_facets(journal);
    let mut raw_exps: Vec<(String, ExperienceRecord)> = Vec::new();
    let mut raw_acts: Vec<(String, ActivityRecord)> = Vec::new();

    for fac in &facets {
        match load_experiences(journal, fac, day, false) {
            Ok(rows) => {
                for row in rows {
                    raw_exps.push((fac.clone(), row));
                }
            }
            Err(_) => {
                log::warn!("glow words: facet experiences unreadable");
            }
        }
        match load_activity_records_readable(journal, fac, day, false) {
            Ok(mut rows) => {
                leave_out_removed(journal, day, &mut rows);
                for row in rows {
                    raw_acts.push((fac.clone(), row));
                }
            }
            Err(_) => {
                log::warn!("glow words: facet activities unreadable");
            }
        }
    }

    let people = LazyCell::new(|| ActivityPeople::load(journal));
    // Whether the id beside a name is, or may be, of someone who is kept out of
    // sight, or was merged into them. Without an id, only the name can tell.
    let is_out_of_sight = |facet: &str, participant: &ActivityRecord| {
        let name = act_str(participant, "name");
        let id = Some(act_str(participant, "entity_id")).filter(|id| !id.is_empty());
        id.is_some()
            && (people.hides_person(Some(facet), name, id)
                || (people.for_agents(Some(facet), name, id))
                    .and_then(|person| person.entity_id)
                    .is_some_and(|id| catalog.hidden_ids.contains(&id)))
    };
    // A word can be from before they were hidden, and today's activities needn't
    // call them by it. Those of the days it was seen on do.
    let mut learned_from = BTreeSet::new();
    if !catalog.hidden_ids.is_empty() {
        for entry in ledger.entries.iter().filter(|e| e.entity_id.is_none()) {
            learned_from.extend([entry.first_seen.as_str(), entry.last_seen.as_str()]);
        }
        learned_from.remove(day);
    }
    let mut earlier_acts: Vec<(String, ActivityRecord)> = Vec::new();
    for (day, facet) in (learned_from.iter()).flat_map(|day| facets.iter().map(move |f| (day, f))) {
        let rows = load_activity_records_readable(journal, facet, day, true).unwrap_or_default();
        earlier_acts.extend(rows.into_iter().map(|row| (facet.clone(), row)));
    }
    let private =
        names_of_people_out_of_sight(raw_acts.iter().chain(&earlier_acts), is_out_of_sight);
    let catalog = &catalog.on_day(&private);

    let mut act_index: BTreeMap<(String, String, String), &ActivityRecord> = BTreeMap::new();
    for (_, act) in &raw_acts {
        let key = (
            day.to_owned(),
            resolved_activity_stream(journal, day, act),
            act_str(act, "id").to_owned(),
        );
        act_index.insert(key, act);
    }

    let mut exps: Vec<String> = Vec::new();
    let mut covered_act_ids: BTreeSet<(String, String, String)> = BTreeSet::new();
    let mut exp_places: Vec<String> = Vec::new();

    for (fac, exp) in &raw_exps {
        if exp.hidden {
            continue;
        }
        let primary_fac = if !fac.is_empty() {
            fac.as_str()
        } else if !exp.primary_facet.is_empty() {
            exp.primary_facet.as_str()
        } else {
            "personal"
        };
        let title = exp.title.trim();
        let mut summary = exp.summary.trim().to_owned();

        let mut linked_acts: Vec<&ActivityRecord> = Vec::new();
        for aref in &exp.activities {
            if aref.id.is_empty() {
                continue;
            }
            let ref_day = if aref.day.is_empty() {
                day.to_owned()
            } else {
                aref.day.clone()
            };
            let key = (
                ref_day,
                normalized_ref_stream(&aref.stream).to_owned(),
                aref.id.clone(),
            );
            covered_act_ids.insert(key.clone());
            if let Some(la) = act_index.get(&key) {
                linked_acts.push(*la);
            }
        }

        if summary.is_empty() {
            let mut fallback_descs = Vec::new();
            for la in &linked_acts {
                if !is_body_record(la)
                    && !is_strava_reading(la)
                    && !is_ops_activity(la)
                    && !is_media_or_browse_activity(la)
                {
                    let d = act_str(la, "description");
                    if !d.is_empty() {
                        fallback_descs.push(d);
                        if fallback_descs.len() >= 3 {
                            break;
                        }
                    }
                }
            }
            if fallback_descs.is_empty() {
                for moment in exp.moments.iter().take(3) {
                    let ms = moment.summary.trim();
                    if !ms.is_empty() {
                        fallback_descs.push(ms);
                    }
                }
            }
            summary = fallback_descs.join(" ");
        }

        if !linked_acts.is_empty() {
            let ops_or_media = linked_acts
                .iter()
                .filter(|la| is_ops_activity(la) || is_media_or_browse_activity(la))
                .count();
            if ops_or_media * 2 >= linked_acts.len() {
                continue;
            }
            if primary_fac != "personal"
                && linked_acts
                    .iter()
                    .all(|la| act_str(la, "activity") == "meeting")
            {
                continue;
            }
        }

        let combined_exp = format!("{title} {summary}");
        if combined_exp.trim().is_empty()
            || TV_MEDIA_ACTIVITY_RE.is_match(&combined_exp)
            || OPS_STRESS_ACTIVITY_RE.is_match(&combined_exp)
        {
            continue;
        }

        let mut clean_locs = Vec::new();
        for loc in &exp.locations {
            let Some(cl) = clean_location_label(loc) else {
                continue;
            };
            let low = cl.to_lowercase();
            if catalog.blocked_entities.contains(&low)
                || catalog.is_private(&low, WordKind::Place)
                || is_retail_chain_phrase(&low)
                || STREET_SUFFIX_RE.is_match(&cl)
                || NON_WARM_PLACE_RE.is_match(&cl)
            {
                continue;
            }
            if !clean_locs
                .iter()
                .any(|existing: &String| existing.eq_ignore_ascii_case(&cl))
            {
                clean_locs.push(cl.clone());
            }
            if !exp_places
                .iter()
                .any(|existing: &String| existing.eq_ignore_ascii_case(&cl))
            {
                exp_places.push(cl);
            }
        }

        let clipped_summary = truncate_chars_ellipsis(&summary, 600);
        let loc_str = if clean_locs.is_empty() {
            String::new()
        } else {
            format!(" ({})", clean_locs.join(", "))
        };
        if title.is_empty() {
            exps.push(format!("- {clipped_summary}"));
        } else {
            exps.push(format!("- {title}{loc_str}: {clipped_summary}"));
        }
    }

    let mut people_interacted: BTreeMap<String, usize> = BTreeMap::new();
    let mut people_known_mentioned: BTreeMap<String, usize> = BTreeMap::new();
    let mut photo_lines: Vec<String> = Vec::new();
    let mut personal_live: Vec<String> = Vec::new();
    let mut creative_moments: Vec<String> = Vec::new();

    for (fac, act) in &raw_acts {
        if act_bool(act, "hidden")
            || is_body_record(act)
            || is_strava_reading(act)
            || is_ops_activity(act)
            || is_media_or_browse_activity(act)
        {
            continue;
        }
        let stream = act_str(act, "stream");
        let activity = act_str(act, "activity");
        let aid = act_str(act, "id");
        let desc = {
            let d = act_str(act, "description");
            if d.is_empty() {
                act_str(act, "title")
            } else {
                d
            }
        };
        if desc.is_empty()
            || solstone_core_format::talent_display::someone_said_openings()
                .iter()
                .any(|opening| desc.starts_with(opening.as_str()))
            || OPS_STRESS_ACTIVITY_RE.is_match(desc)
        {
            continue;
        }

        let dl = desc.to_lowercase();
        let is_meeting_or_work_call = activity == "meeting"
            || dl.contains("video conference")
            || dl.contains("video call")
            || dl.contains("recruiting")
            || dl.contains("investor")
            || dl.contains("cohort");
        let is_personal_live = fac == "personal" && !is_meeting_or_work_call;

        if is_personal_live && let Some(parts) = act.get("participation").and_then(Value::as_array)
        {
            for p in parts {
                let Some(obj) = p.as_object() else {
                    continue;
                };
                let nm = obj
                    .get("name")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                let role = obj
                    .get("role")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                if nm.is_empty() || nm.starts_with("Speaker ") || nm.starts_with('@') {
                    continue;
                }
                let nl = nm.to_lowercase();
                if catalog.blocked_entities.contains(&nl)
                    || catalog.is_hidden_name_typed(nm, Some("Person"))
                    || catalog.is_private(&nl, WordKind::Person)
                    || is_out_of_sight(fac, obj)
                    || is_hard_system_token(&nl)
                    || is_owner_self_name(&nl, owner, &catalog.distinct_other_persons)
                {
                    continue;
                }
                if role == "attendee" || role == "heard" {
                    *people_interacted.entry(nm.to_owned()).or_insert(0) += 1;
                } else if role == "mentioned" && catalog.personal_circle.contains(&nl) {
                    *people_known_mentioned.entry(nm.to_owned()).or_insert(0) += 1;
                }
            }
        }

        let act_key = (
            day.to_owned(),
            resolved_activity_stream(journal, day, act),
            aid.to_owned(),
        );
        if covered_act_ids.contains(&act_key) {
            continue;
        }
        let clipped_desc = truncate_chars_ellipsis(desc, 220);

        if stream == "photos" {
            if photo_lines.len() < 10 {
                photo_lines.push(format!("- {clipped_desc}"));
            }
        } else if is_personal_live {
            if personal_live.len() < 14 {
                personal_live.push(format!("- {clipped_desc}"));
            }
        } else if fac != "personal"
            && activity == "social"
            && !is_meeting_or_work_call
            && creative_moments.len() < 3
        {
            creative_moments.push(format!("- {clipped_desc}"));
        }
    }

    let mut all_places: Vec<String> = Vec::new();
    let source_places = if !exp_places.is_empty() {
        exp_places
    } else {
        gather_fallback_location_places(journal, day, &catalog.blocked_entities)
    };
    for place in source_places {
        let low = place.to_lowercase();
        if !place.is_empty()
            && !all_places
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&place))
            && !catalog.blocked_entities.contains(&low)
            && !catalog.is_private(&low, WordKind::Place)
            && !is_retail_chain_phrase(&low)
        {
            all_places.push(place);
            if all_places.len() >= 5 {
                break;
            }
        }
    }

    let mut project_lines: Vec<String> = Vec::new();
    if !catalog.personal_projects.is_empty() {
        let mut personal_haystack = String::new();
        for slice in [
            glow_lines.as_slice(),
            exps.as_slice(),
            personal_live.as_slice(),
            creative_moments.as_slice(),
            cal_events.as_slice(),
            photo_lines.as_slice(),
        ] {
            for line in slice {
                personal_haystack.push_str(&line.to_lowercase());
                personal_haystack.push('\n');
            }
        }
        if !personal_haystack.is_empty() {
            for (canon, (disp, desc)) in &catalog.personal_projects {
                let mentioned = super::decay::contains_word_bounded(&personal_haystack, canon)
                    || catalog.rev_aliases.get(canon).is_some_and(|aliases| {
                        aliases
                            .iter()
                            .any(|al| super::decay::contains_word_bounded(&personal_haystack, al))
                    });
                if mentioned {
                    if desc.is_empty() {
                        project_lines.push(format!("- {disp}"));
                    } else {
                        project_lines.push(format!("- {disp}: {desc}"));
                    }
                    if project_lines.len() >= 6 {
                        break;
                    }
                }
            }
        }
    }

    let mut day_first_fulls: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for nm in people_interacted
        .keys()
        .chain(people_known_mentioned.keys())
    {
        let parts: Vec<&str> = nm.split_whitespace().collect();
        if parts.len() >= 2 {
            day_first_fulls
                .entry(parts[0].to_lowercase())
                .or_default()
                .insert(nm.to_lowercase());
        }
    }
    let mut day_ambig = catalog.ambiguous_first_names.clone();
    for (first, fulls) in day_first_fulls {
        if fulls.len() >= 2 {
            day_ambig.insert(first);
        }
    }

    let mut interacted_ranked: Vec<(String, usize)> = people_interacted
        .iter()
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    interacted_ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut mentioned_ranked: Vec<(String, usize)> = people_known_mentioned
        .iter()
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    mentioned_ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut people_lines = Vec::new();
    let mut seen_p = BTreeSet::new();

    for (nm, _) in interacted_ranked
        .into_iter()
        .take(6)
        .chain(mentioned_ranked.into_iter().take(4))
    {
        let key = nm.to_lowercase();
        if seen_p.contains(&key)
            || catalog.blocked_entities.contains(&key)
            || is_owner_self_name(&key, owner, &catalog.distinct_other_persons)
        {
            continue;
        }
        seen_p.insert(key.clone());
        let role_tag = if people_interacted.contains_key(&nm) {
            "interacted"
        } else {
            "mentioned"
        };
        let parts: Vec<&str> = nm.split_whitespace().collect();
        let first = parts
            .first()
            .map(|p| p.to_lowercase())
            .unwrap_or_else(|| key.clone());
        let mut display_name = truncate_chars_ellipsis(&nm, 64);
        let mut ambig_note = "";
        if parts.len() >= 2 {
            let collides_with_owner =
                is_owner_self_name(&first, owner, &catalog.distinct_other_persons);
            // The first name alone would be someone blocked or hidden.
            let is_private = catalog.is_private(&first, WordKind::Person);
            if day_ambig.contains(&first) || collides_with_owner || is_private {
                ambig_note = " [ambiguous: use full name]";
            } else {
                display_name = truncate_chars_ellipsis(parts[0], 64);
            }
        }
        if let Some((_, pdesc)) = catalog.person_descs.get(&key) {
            if OPS_STRESS_ACTIVITY_RE.is_match(pdesc) {
                continue;
            }
            if pdesc.is_empty() {
                people_lines.push(format!("- {display_name} ({role_tag}){ambig_note}"));
            } else {
                people_lines.push(format!(
                    "- {display_name} ({role_tag}){ambig_note}: {pdesc}"
                ));
            }
        } else if role_tag == "interacted" {
            people_lines.push(format!("- {display_name} ({role_tag}){ambig_note}"));
        }
        if people_lines.len() >= 8 {
            break;
        }
    }

    let delta_days = ledger
        .last_tended_day
        .as_deref()
        .map_or(0, |last| super::decay::days_between(last, day));
    let mut decayed_entries: Vec<(f64, &super::decay::LedgerEntry)> = ledger
        .entries
        .iter()
        .filter_map(|entry| {
            if catalog.is_private(&entry.word, entry.kind) && !catalog.is_of_someone_shown(entry) {
                return None;
            }
            let sc = decay_score(entry.importance, entry.days_seen, delta_days);
            (sc >= PRUNE_FLOOR).then_some((sc, entry))
        })
        .collect();
    decayed_entries.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then_with(|| b.1.days_seen.cmp(&a.1.days_seen))
            .then_with(|| a.1.word.cmp(&b.1.word))
    });

    let mut active_lines: Vec<String> = decayed_entries
        .iter()
        .filter(|(sc, _)| *sc >= 0.25)
        .take(80)
        .map(|(sc, e)| {
            format!(
                "{} ({}, {:.2}, {}d)",
                e.word,
                e.kind.as_str(),
                sc,
                e.days_seen
            )
        })
        .collect();
    let mut fading_lines: Vec<String> = decayed_entries
        .iter()
        .filter(|(sc, _)| *sc < 0.25)
        .take(25)
        .map(|(sc, e)| {
            format!(
                "{} ({}, {:.2}, {}d)",
                e.word,
                e.kind.as_str(),
                sc,
                e.days_seen
            )
        })
        .collect();

    let (mut full_ctx, mut today_text, mut has_today_content) = compose_sections(
        &iso_day,
        &glow_lines,
        &exps,
        &body_lines,
        &cal_events,
        &photo_lines,
        &personal_live,
        &creative_moments,
        &project_lines,
        &all_places,
        &people_lines,
        &active_lines,
        &fading_lines,
    );

    // Deterministic trimming ladder: keeps Glow captures, Body/Health, Projects,
    // Places, People, and top Active ledger words intact while staying <= 24,000 bytes.
    if full_ctx.len() > MAX_CONTEXT_BYTES {
        creative_moments.truncate(2);
        personal_live.truncate(8);
        photo_lines.truncate(6);
        for item in &mut exps {
            *item = truncate_chars_ellipsis(item, 380);
        }
        (full_ctx, today_text, has_today_content) = compose_sections(
            &iso_day,
            &glow_lines,
            &exps,
            &body_lines,
            &cal_events,
            &photo_lines,
            &personal_live,
            &creative_moments,
            &project_lines,
            &all_places,
            &people_lines,
            &active_lines,
            &fading_lines,
        );
    }

    if full_ctx.len() > MAX_CONTEXT_BYTES {
        creative_moments.clear();
        personal_live.truncate(4);
        photo_lines.truncate(3);
        fading_lines.clear();
        for item in &mut exps {
            *item = truncate_chars_ellipsis(item, 200);
        }
        (full_ctx, today_text, has_today_content) = compose_sections(
            &iso_day,
            &glow_lines,
            &exps,
            &body_lines,
            &cal_events,
            &photo_lines,
            &personal_live,
            &creative_moments,
            &project_lines,
            &all_places,
            &people_lines,
            &active_lines,
            &fading_lines,
        );
    }

    if full_ctx.len() > MAX_CONTEXT_BYTES {
        personal_live.clear();
        photo_lines.clear();
        cal_events.truncate(5);
        exps.truncate(12);
        active_lines.truncate(40);
        (full_ctx, today_text, has_today_content) = compose_sections(
            &iso_day,
            &glow_lines,
            &exps,
            &body_lines,
            &cal_events,
            &photo_lines,
            &personal_live,
            &creative_moments,
            &project_lines,
            &all_places,
            &people_lines,
            &active_lines,
            &fading_lines,
        );
    }

    while full_ctx.len() > MAX_CONTEXT_BYTES && !exps.is_empty() {
        exps.pop();
        (full_ctx, today_text, has_today_content) = compose_sections(
            &iso_day,
            &glow_lines,
            &exps,
            &body_lines,
            &cal_events,
            &photo_lines,
            &personal_live,
            &creative_moments,
            &project_lines,
            &all_places,
            &people_lines,
            &active_lines,
            &fading_lines,
        );
    }

    if full_ctx.len() > MAX_CONTEXT_BYTES {
        active_lines.truncate(20);
        cal_events.clear();
        (full_ctx, today_text, has_today_content) = compose_sections(
            &iso_day,
            &glow_lines,
            &exps,
            &body_lines,
            &cal_events,
            &photo_lines,
            &personal_live,
            &creative_moments,
            &project_lines,
            &all_places,
            &people_lines,
            &active_lines,
            &fading_lines,
        );
    }

    if full_ctx.len() > MAX_CONTEXT_BYTES {
        let cut = full_ctx.floor_char_boundary(MAX_CONTEXT_BYTES);
        full_ctx.truncate(cut);
    }

    DayContext {
        full_context: full_ctx,
        today_text,
        has_today_content,
        day_ambig,
        private,
    }
}
