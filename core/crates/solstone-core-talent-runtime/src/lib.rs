// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native, closed-set talent execution worker.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_generate::{
    ContentPart, GenerateRequest, GenerateResponse, OneShotClient, ReasonCodeValue, RefusedResponse,
};
use solstone_core_system_health::{DataState, read_segment_data_state};

pub mod activity_contract;
pub mod activity_media;
pub mod assemble;
mod browser_reading;
mod client_diagnostics;
pub mod conditional_segment;
pub mod contract;
mod daily_execution;
pub mod daily_location;
pub mod daily_prepare;
pub mod daily_recovery;
pub mod documents;
pub mod entities;
pub mod experiences;
pub mod facet_description;
mod floor_reading;
mod folder_files;
#[cfg(feature = "glow-dev")]
pub mod glow_words;
mod import_facet;
pub mod morning_briefing;
pub mod owner_actors;
mod partial_input;
pub mod participation;
mod participation_floor;
pub mod possible_names;
pub mod prepare;
mod product_names;
mod prompt_context;
pub mod pulse;
mod screen_batch;
mod sense_grounding;
mod sense_idle;
mod sense_redaction;
pub mod source_passages;
pub mod speaker_attribution;
pub mod story;
mod story_input;
mod story_messages;
#[cfg(test)]
mod story_source_conformance;
mod terminal_reading;
mod transactions;
mod transcript;
mod usage;
pub mod weekly_reflection;

#[cfg(test)]
mod weekly_reader_tie;
pub mod writers;

#[cfg(test)]
mod test_support;

use contract::{CommitDisposition, GateDecision, PrePostState, resolve_hook};
pub use terminal_reading::{ShownLines, terminal_shown_lines};
pub use transcript::{agent_speakers, voice_names, voice_names_checked, voice_names_in};

/// Config key honored by the speaker_attribution and possible-names pre-steps,
/// which then write nothing. Not a general per-stage dry-run flag.
pub(crate) const DRY_RUN_KEY: &str = "dry_run";

#[derive(Clone, Debug)]
pub struct ExecutionContext {
    pub journal: PathBuf,
}

/// A request a stage frames itself: its instruction as the system
/// instruction and one text as the only content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FramedRequest {
    pub system_instruction: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct PreparedTalent {
    pub name: String,
    pub config: Map<String, Value>,
    transaction: Option<transactions::Input>,
    preview_language: Option<PreviewLanguage>,
    /// Set once a morning briefing's day is written into its request.
    briefing: Option<morning_briefing::BriefingInput>,
    diagnostic_locale: Option<String>,
    /// Bound to the exact loaded text, before sparse notes or request fitting.
    pub(crate) passage_layout: Option<([u8; 32], solstone_core_transcripts::TranscriptLayout)>,
    pub(crate) topic_input_kinds:
        Option<std::collections::BTreeSet<solstone_core_format::content::AdmittedCategory>>,
    pub(crate) entry_sources: Vec<Option<solstone_core_transcripts::EntrySource>>,
    /// What terminal sampling read and left out, emitted once with the run.
    pub(crate) terminal_reading: Option<Value>,
    /// What participation floor sampling read and left out, emitted once with the run.
    pub(crate) participation_floor: Option<Value>,
    pub(crate) story_input: Option<story_input::Candidate>,
    pub(crate) story_document: Option<solstone_core_format::stored_markdown::Document>,
    pub(crate) story_messages: Option<story_messages::Candidate>,
    pub(crate) story_input_used: bool,
    /// Preparation made the Story packet the input because the whole request
    /// would not fit the floor window: it is the input on every backend.
    pub(crate) story_input_fitted: bool,
    /// A smaller text for a window too small for a long document or browser segment.
    pub(crate) floor_reading: Option<floor_reading::FloorReading>,
    /// Content-free record of a browser or document floor reading over the floor budget.
    pub(crate) floor_reading_event: Option<Value>,
    /// Set only by a stage's prompt override; a request cannot supply it.
    pub(crate) framed_request: Option<FramedRequest>,
    /// The owner turned on `debug.log_talent_requests`, so every generate
    /// request this run sends is logged. Pulse logs its request regardless.
    pub(crate) log_generate_input: bool,
}

#[derive(Clone, Debug)]
struct PreviewLanguage {
    locale: String,
    skip_is_code: bool,
}

impl PreparedTalent {
    fn diagnostic_locale(&self) -> &str {
        self.diagnostic_locale
            .as_deref()
            .unwrap_or(solstone_core_cli_copy::ENGLISH)
    }

    fn stage_locale(&self) -> &str {
        self.preview_language
            .as_ref()
            .map_or(solstone_core_cli_copy::ENGLISH, |display| &display.locale)
    }

    fn skip_locale(&self) -> &str {
        self.preview_language
            .as_ref()
            .filter(|display| !display.skip_is_code)
            .map_or(solstone_core_cli_copy::ENGLISH, |display| &display.locale)
    }

    pub fn new(name: String, config: Map<String, Value>) -> Self {
        Self {
            name,
            config,
            transaction: None,
            preview_language: None,
            briefing: None,
            diagnostic_locale: None,
            passage_layout: None,
            topic_input_kinds: None,
            entry_sources: Vec::new(),
            terminal_reading: None,
            participation_floor: None,
            story_input: None,
            story_document: None,
            story_messages: None,
            story_input_used: false,
            story_input_fitted: false,
            floor_reading: None,
            floor_reading_event: None,
            framed_request: None,
            log_generate_input: false,
        }
    }
}

fn entity_read_detail(locale: &str, error: &solstone_core_entity::EntityStoreError) -> String {
    use solstone_core_entity::EntityStoreError;
    use solstone_core_talent_cli::preview::{path_detail, read_detail};
    match error {
        EntityStoreError::Read(error) => read_detail(locale, error),
        EntityStoreError::Path(error) => path_detail(locale, error),
        EntityStoreError::IdentityNotObject { path } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.identity.object",
            [("path", &(path.display()))],
        ),
        _ => error.to_string(),
    }
}

#[cfg(test)]
pub(crate) fn detected_resolution_entities(
    journal: &Path,
    facet: &str,
    day: &str,
) -> Result<Vec<solstone_core_entity::EntityResolutionEntity>, String> {
    let live = solstone_core_entity::LiveTypes::of(&[]);
    Ok(detected_resolution_entities_with_polite_meta(journal, facet, day, &live)?.0)
}

/// What a relation says about the name it points to: who someone works with or
/// knows is never a place, and what they use or made isn't a person's courtesy
/// name.
pub(crate) fn relation_target_name_of(kind: &str) -> solstone_core_entity_matching::NameOf {
    use solstone_core_entity_matching::NameOf;
    match kind {
        "works-with" | "reports-to" | "family-of" | "knows" => NameOf::PERSON,
        "works-at" | "uses" | "created" => NameOf::THING,
        _ => NameOf::UNKNOWN,
    }
}

/// The day's detected rows as candidates, each lending the id of the entity it
/// stands for.
pub(crate) fn detected_resolution_entities_with_polite_meta(
    journal: &Path,
    facet: &str,
    day: &str,
    live: &solstone_core_entity::LiveTypes<'_>,
) -> Result<
    (
        Vec<solstone_core_entity::EntityResolutionEntity>,
        Vec<solstone_core_entity_matching::PoliteCandidateMeta>,
    ),
    String,
> {
    let pairs = solstone_core_facets::read_detected_entities(journal, facet, day)
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter_map(|value| value.as_object().cloned())
        .map(|item| {
            let entity_type = item.get("type").and_then(Value::as_str);
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let entity = solstone_core_entity::EntityResolutionEntity {
                id: live.row_entity_id(item.get("id").and_then(Value::as_str), &name, entity_type),
                name,
                aka: string_values(&item, "aka"),
                emails: string_values(&item, "emails"),
                blocked: item
                    .get("blocked")
                    .is_some_and(solstone_core_facets::activity_value_truthy),
            };
            let meta =
                solstone_core_entity_matching::PoliteCandidateMeta::typed(entity_type, false);
            (entity, meta)
        })
        .unzip();
    Ok(pairs)
}

/// Who a Story or participation row names, read before any fuzzy matching.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NamedActor {
    /// The journal owner: "you", or one of the owner's own names.
    Owner,
    /// An AI assistant acting for the owner; never resolved to anyone.
    Agent,
    /// The source does not show who; never guessed.
    Unknown,
    /// Anyone else, resolved by ordinary entity matching.
    Other,
}

pub(crate) const AGENT_ACTOR: &str = "your agent";
pub(crate) const UNKNOWN_ACTOR: &str = "unknown";

/// Self-reference labels that mean the journal owner rather than another person
/// (second-person narrative labels plus first-person labels from messaging captures
/// and transcripts). Never treated as a proper name for phonetic matching or promotion.
pub(crate) const OWNER_SELF_PRONOUNS: &[&str] = &["you", "yourself", "me", "myself", "i"];

pub(crate) fn is_owner_self_pronoun(name: &str) -> bool {
    let folded = fold_name(name);
    OWNER_SELF_PRONOUNS.contains(&folded.as_str())
}

/// The journal owner as derived rows refer to them: the principal entity's
/// id and every name that means the owner.
pub(crate) struct JournalOwner {
    pub(crate) id: Option<String>,
    /// The principal entity's display name.
    pub(crate) name: Option<String>,
    names: Vec<String>,
    /// The owner's own names as written, for multi-word and surname [`Self::sounds_like`].
    pub(crate) forms: Vec<String>,
    /// Normalized full owner forms (excluding pronouns and derived given/initial
    /// forms), for Layer A polite honorific matching in [`Self::actor`].
    normalized_forms: Vec<String>,
    /// Single-word owner tokens (>= 4 chars) admitted for guarded phonetic
    /// [`Self::sounds_like`] only when no admitted non-principal `Person`
    /// shares or phonetically collides with them.
    single_word_targets: Vec<String>,
    /// Exact folded names and aliases of admitted non-principal `Person`
    /// entities, which [`Self::sounds_like`] never claims for the owner.
    other_person_exact_names: BTreeSet<String>,
    /// Whole-journal Layer A polite guards (colliding colleagues, including
    /// legacy untyped `Person` records, and conflicting role titles across live
    /// and blocked `Person` records), shared with every `PoliteGuards`-backed
    /// matcher.
    polite_guards: solstone_core_entity_matching::PoliteGuards,
}

/// The fewest letters a multi-word or surname variant needs before it can be
/// heard as the owner's.
const OWNER_VARIANT_MIN_CHARS: usize = 6;
/// The fewest letters a guarded single-word owner token needs before a
/// phonetic mishearing can be taken for the owner.
const OWNER_SINGLE_WORD_MIN_CHARS: usize = 4;
/// The fewest sounds a key needs to count for surnames and multi-word matches:
/// a short key ("Miller" is `MLR`) is shared by too many other names.
const OWNER_VARIANT_MIN_KEY: usize = 4;
/// The fewest sounds a guarded single-word token needs for phonetic matching.
const OWNER_SINGLE_WORD_MIN_KEY: usize = 2;
/// A sound-alike: the same key, a spelling at least this similar, and lengths
/// within the possible-names sound-match ratios.
const OWNER_SOUND_MIN_RATIO: f64 = 70.0;
const OWNER_SOUND_LENGTH_RATIO: std::ops::RangeInclusive<f64> = 0.67..=1.5;

impl JournalOwner {
    pub(crate) fn load(journal: &Path) -> Result<Self, String> {
        let entities = solstone_core_entity::load_all_journal_entities(journal)
            .map_err(|error| error.to_string())?;
        Ok(Self::from_entities(journal, &entities))
    }

    pub(crate) fn from_entities(
        journal: &Path,
        entities: &[solstone_core_entity::JournalEntity],
    ) -> Self {
        // An entity saved with no type is a person here, as it is everywhere else.
        let is_person = |entity: &solstone_core_entity::JournalEntity| {
            solstone_core_entity::entity_type_is_person(entity.entity_type())
                && !entity.is_blocked()
                && !entity.value["name"]
                    .as_str()
                    .is_some_and(solstone_core_entity::is_placeholder_name)
        };
        let principals = entities
            .iter()
            .filter(|entity| entity.is_principal() && is_person(entity))
            .collect::<Vec<_>>();
        // Two principals is a damaged identity: name no one rather than guess.
        let principal = (principals.len() == 1).then(|| &principals[0]);

        let mut other_person_exact_names = BTreeSet::new();
        let mut other_person_tokens = Vec::new();
        let mut other_person_given_initials = BTreeSet::new();
        for entity in entities.iter().filter(|entity| {
            is_person(entity)
                && !entity.is_principal()
                && principal.is_none_or(|p| p.id != entity.id)
        }) {
            let value = entity.value.as_object().cloned().unwrap_or_default();
            for raw in value
                .get("name")
                .and_then(Value::as_str)
                .into_iter()
                .map(str::to_owned)
                .chain(string_values(&value, "aka"))
            {
                let folded = fold_name(&raw);
                if !folded.is_empty() {
                    other_person_exact_names.insert(folded);
                }
                let raw_words = raw
                    .split_whitespace()
                    .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()))
                    .filter(|t| !t.is_empty())
                    .collect::<Vec<_>>();
                if raw_words.len() >= 2
                    && let Some(last_initial) = raw_words[raw_words.len() - 1]
                        .chars()
                        .next()
                        .map(|c| c.to_lowercase().to_string())
                {
                    other_person_given_initials.insert((raw_words[0].to_lowercase(), last_initial));
                }
                for clean in raw_words {
                    if possible_names::retrieval::compact(clean).chars().count() >= 2 {
                        other_person_tokens.push(clean.to_owned());
                    }
                }
            }
        }
        let collides_with_other_person = |token: &str| -> bool {
            let tok_compact = possible_names::retrieval::compact(token);
            if tok_compact.is_empty() {
                return false;
            }
            let tok_key = possible_names::phon::key(token);
            other_person_tokens.iter().any(|other| {
                let other_compact = possible_names::retrieval::compact(other);
                if other_compact == tok_compact {
                    return true;
                }
                if !tok_key.is_empty() && possible_names::phon::key(other) == tok_key {
                    return true;
                }
                possible_names::retrieval::near_spelling(other, token)
            })
        };

        let mut raw_forms = solstone_core_entity::journal_identity_names(journal);
        if let Some(entity) = principal {
            let value = entity.value.as_object().cloned().unwrap_or_default();
            raw_forms.extend(value.get("name").and_then(Value::as_str).map(str::to_owned));
            raw_forms.extend(string_values(&value, "aka"));
        }
        let forms: Vec<String> = raw_forms
            .into_iter()
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty() && !is_owner_self_pronoun(name))
            .collect();
        let mut names: Vec<String> = OWNER_SELF_PRONOUNS
            .iter()
            .copied()
            .map(str::to_owned)
            .collect();
        names.extend(forms.iter().cloned());

        // Extract given-name tokens and "First L" / "First L." forms from
        // multi-word owner names (e.g. "Will", "Will S" from "Will Sterling")
        // when no admitted non-principal Person collides.
        let mut derived_given_names = Vec::new();
        let mut derived_initial_forms = Vec::new();
        for form in &forms {
            let words = form.split_whitespace().collect::<Vec<_>>();
            if words.len() >= 2 {
                let given = words[0].trim_matches(|c: char| !c.is_alphanumeric());
                if possible_names::retrieval::compact(given).chars().count() >= 2 {
                    if !is_owner_self_pronoun(given)
                        && !collides_with_other_person(given)
                        && !derived_given_names
                            .iter()
                            .any(|seen: &String| seen.eq_ignore_ascii_case(given))
                    {
                        derived_given_names.push(given.to_owned());
                    }
                    let last = words[words.len() - 1].trim_matches(|c: char| !c.is_alphanumeric());
                    if let Some(initial) = last.chars().next() {
                        let initial_lower = initial.to_lowercase().to_string();
                        let pair = (given.to_lowercase(), initial_lower);
                        if !other_person_given_initials.contains(&pair) {
                            derived_initial_forms.push(format!("{given} {initial}"));
                            derived_initial_forms.push(format!("{given} {initial}."));
                        }
                    }
                }
            }
        }
        names.extend(derived_given_names.iter().cloned());
        names.extend(derived_initial_forms);

        let mut single_word_targets = Vec::new();
        for candidate in forms.iter().chain(&derived_given_names) {
            if candidate.split_whitespace().count() != 1 {
                continue;
            }
            let clean = candidate.trim_matches(|c: char| !c.is_alphanumeric());
            let compact = possible_names::retrieval::compact(clean);
            let key = possible_names::phon::key(clean);
            if compact.chars().count() >= OWNER_SINGLE_WORD_MIN_CHARS
                && key.chars().count() >= OWNER_SINGLE_WORD_MIN_KEY
                && !collides_with_other_person(clean)
                && !single_word_targets
                    .iter()
                    .any(|seen: &String| possible_names::retrieval::compact(seen) == compact)
            {
                single_word_targets.push(clean.to_owned());
            }
        }

        let mut normalized_forms = Vec::new();
        for form in &forms {
            let normalized = solstone_core_entity_matching::normalize_resolution_query(form);
            if !normalized.is_empty() && !normalized_forms.contains(&normalized) {
                normalized_forms.push(normalized);
            }
        }

        let mut folded = Vec::new();
        for name in names.iter().map(|name| fold_name(name)) {
            if !name.is_empty() && !folded.contains(&name) {
                folded.push(name);
            }
        }
        let polite_guards = solstone_core_entity::polite_guards_from_entities(
            entities,
            forms.iter().map(String::as_str),
        );
        Self {
            id: principal.map(|entity| entity.id.clone()),
            name: principal
                .and_then(|entity| entity.value.get("name"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
            names: folded,
            forms,
            normalized_forms,
            single_word_targets,
            other_person_exact_names,
            polite_guards,
        }
    }

    pub(crate) fn actor(&self, name: &str) -> NamedActor {
        self.actor_with_polite(name, true)
    }

    pub(crate) fn actor_with_polite(&self, name: &str, allow_polite: bool) -> NamedActor {
        let folded = fold_name(name);
        if folded == AGENT_ACTOR {
            NamedActor::Agent
        } else if folded.is_empty() || folded == UNKNOWN_ACTOR {
            NamedActor::Unknown
        } else if self.names.contains(&folded) {
            NamedActor::Owner
        } else if allow_polite && !self.other_person_exact_names.contains(&folded) {
            let normalized = solstone_core_entity_matching::normalize_resolution_query(name);
            let probe_base = solstone_core_entity_matching::polite_base_normalized(&normalized);
            if !probe_base.is_empty()
                && self
                    .polite_guards
                    .allows_polite_base(true, true, probe_base)
                && self.normalized_forms.iter().any(|form| {
                    form != &normalized
                        && solstone_core_entity_matching::polite_base_normalized(form) == probe_base
                })
            {
                NamedActor::Owner
            } else {
                NamedActor::Other
            }
        } else {
            NamedActor::Other
        }
    }

    /// If `name` matches one of the owner's configured full forms via Layer A
    /// polite-base equivalence (whether the detected name or the configured
    /// owner form carries the polite honorific), return the matching configured
    /// form as written — preferring a bare form when multiple configured forms
    /// share the base — so first-principal promotion resolves to the configured
    /// owner identity.
    pub(crate) fn canonical_polite_form(&self, name: &str) -> Option<&str> {
        let normalized = solstone_core_entity_matching::normalize_resolution_query(name);
        let probe_base = solstone_core_entity_matching::polite_base_normalized(&normalized);
        if probe_base.is_empty()
            || !self
                .polite_guards
                .allows_polite_base(true, true, probe_base)
        {
            return None;
        }
        self.forms
            .iter()
            .filter(|form| {
                let form_norm = solstone_core_entity_matching::normalize_resolution_query(form);
                solstone_core_entity_matching::polite_base_normalized(&form_norm) == probe_base
            })
            .min_by_key(|form| solstone_core_entity_matching::honorific_specificity(form))
            .map(String::as_str)
    }

    /// Whether `name`, which [`Self::actor`] does not take as the owner, is
    /// how speech recognition or a talent wrote one of the owner's own names:
    /// a near spelling (the possible-names spelling route), or the same sound
    /// with a spelling not far off. Each whole multi-word name counts, its
    /// distinctive surname alone counts, and guarded >= 4-char single-word
    /// owner tokens count phonetically when no admitted non-principal Person
    /// collides with them.
    pub(crate) fn sounds_like(&self, name: &str) -> bool {
        if self.other_person_exact_names.contains(&fold_name(name)) {
            return false;
        }
        let normalized = solstone_core_entity_matching::normalize_resolution_query(name);
        // Valid full-form owner polite matches already return `NamedActor::Owner`
        // in `actor`; anything remaining with a Layer A polite suffix is either a
        // derived given/surname polite form (`Alice님`, `Aliceさん`) or a form
        // blocked by `polite_guards`, so phonetic `sounds_like` must never claim
        // it.
        if solstone_core_entity_matching::strip_polite_honorific_normalized(&normalized).is_some() {
            return false;
        }
        if self.forms.iter().any(|form| {
            solstone_core_entity_matching::has_role_title_mismatch(name, form)
                || owner_targets(form).iter().any(|(target, _)| {
                    solstone_core_entity_matching::has_role_title_mismatch(name, target)
                })
        }) || self
            .single_word_targets
            .iter()
            .any(|form| solstone_core_entity_matching::has_role_title_mismatch(name, form))
        {
            return false;
        }
        let probe_base = solstone_core_entity_matching::polite_base_normalized(&normalized);
        if !probe_base.is_empty()
            && !self
                .polite_guards
                .allows_polite_base(true, true, probe_base)
            && (self.normalized_forms.iter().any(|form| {
                solstone_core_entity_matching::polite_base_normalized(form) == probe_base
            }) || self
                .forms
                .iter()
                .flat_map(|form| owner_targets(form))
                .any(|(target, _)| {
                    let target_norm =
                        solstone_core_entity_matching::normalize_resolution_query(&target);
                    solstone_core_entity_matching::polite_base_normalized(&target_norm)
                        == probe_base
                }))
        {
            return false;
        }
        let heard = possible_names::retrieval::compact(name);
        let heard_length = heard.chars().count();
        if heard_length < OWNER_SINGLE_WORD_MIN_CHARS {
            return false;
        }
        let heard_key = possible_names::phon::key(name);
        if name.split_whitespace().count() == 1
            && self.single_word_targets.iter().any(|form| {
                let target = possible_names::retrieval::compact(form);
                let length = target.chars().count();
                let key = possible_names::phon::key(form);
                if length < OWNER_SINGLE_WORD_MIN_CHARS
                    || key.chars().count() < OWNER_SINGLE_WORD_MIN_KEY
                {
                    return false;
                }
                if heard == target {
                    return true;
                }
                heard_key == key
                    && OWNER_SOUND_LENGTH_RATIO.contains(&(heard_length as f64 / length as f64))
                    && rapidfuzz::fuzz::ratio(heard.chars(), target.chars()) * 100.0
                        >= OWNER_SOUND_MIN_RATIO
            })
        {
            return true;
        }
        if heard_length < OWNER_VARIANT_MIN_CHARS {
            return false;
        }
        self.forms
            .iter()
            .flat_map(|form| owner_targets(form))
            .any(|(form, surname)| {
                let target = possible_names::retrieval::compact(&form);
                let length = target.chars().count();
                let key = possible_names::phon::key(&form);
                if length < OWNER_VARIANT_MIN_CHARS
                    || (surname && key.chars().count() < OWNER_VARIANT_MIN_KEY)
                {
                    return false;
                }
                if heard == target {
                    return true;
                }
                if possible_names::retrieval::near_spelling(name, &form) {
                    return true;
                }
                heard_key == key
                    && key.chars().count() >= OWNER_VARIANT_MIN_KEY
                    && OWNER_SOUND_LENGTH_RATIO.contains(&(heard_length as f64 / length as f64))
                    && rapidfuzz::fuzz::ratio(heard.chars(), target.chars()) * 100.0
                        >= OWNER_SOUND_MIN_RATIO
            })
    }
}

/// A full owner name `form` as a whole, then its surname alone: the words
/// after the first ("Van Dusen"), and the last word when that differs.
fn owner_targets(form: &str) -> Vec<(String, bool)> {
    let words = form.split_whitespace().collect::<Vec<_>>();
    if words.len() < 2 {
        return Vec::new();
    }
    let mut targets = vec![(words.join(" "), false), (words[1..].join(" "), true)];
    if words.len() >= 3 {
        targets.push((words[words.len() - 1].to_owned(), true));
    }
    targets
}

fn fold_name(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn string_values(value: &Map<String, Value>, field: &str) -> Vec<String> {
    value
        .get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

pub fn check_segment_has_no_input(
    journal: &Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
    sources: &Map<String, Value>,
    now: Timestamp,
) -> bool {
    if !transcript::sources_are_enabled(sources) {
        return false;
    }
    let (text, counts, memory) =
        transcript::load_segment_transcript(journal, day, segment, stream, sources);
    if memory.incomplete || memory.unread {
        return false;
    }
    if solstone_core_transcripts::is_no_input(&text, &counts) {
        return true;
    }
    let data_state = read_segment_data_state(journal, day, segment, stream, now);
    // Talent output is not a detected modality. A talent-only segment has real transcript text
    // and an empty map, so the non-empty guard prevents vacuous all() gating it.
    !data_state.0.is_empty()
        && data_state
            .0
            .values()
            .all(|state| state == DataState::Empty.as_str())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StageErrorExtra {
    day: String,
    facet: Option<String>,
    owner_conflict_kind: Option<&'static str>,
    reason_code_override: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageError {
    pub phase: &'static str,
    pub stage: &'static str,
    pub talent: String,
    pub detail: String,
    detail_copy: Option<solstone_core_cli_copy::MessageDetail>,
    pub usage: Option<Box<Value>>,
    pub degraded: Option<Box<Value>>,
    extra: Option<Box<StageErrorExtra>>,
}

impl StageError {
    pub fn display_in(&self, locale: &str) -> String {
        let detail = self
            .detail_copy
            .as_ref()
            .map(|cause| cause.render_for_output(Some(locale)));
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.failure",
            [
                ("phase", &(self.phase)),
                ("stage", &(self.stage)),
                ("talent", &(self.talent)),
                ("detail", &detail.as_deref().unwrap_or(&self.detail)),
            ],
        )
    }

    pub fn reason_code(&self) -> &'static str {
        if let Some(code) = self
            .extra
            .as_ref()
            .and_then(|extra| extra.reason_code_override)
        {
            code
        } else if self.phase == "conflict" {
            "daily_owner_conflict"
        } else if self.stage == "daily_output_validation" {
            "schema_invalid"
        } else {
            "talent_stage_failed"
        }
    }

    pub fn day(&self) -> &str {
        self.extra
            .as_ref()
            .map(|extra| extra.day.as_str())
            .unwrap_or("")
    }

    pub fn facet(&self) -> Option<&str> {
        self.extra.as_ref().and_then(|extra| extra.facet.as_deref())
    }

    pub fn owner_conflict_kind(&self) -> Option<&'static str> {
        self.extra
            .as_ref()
            .and_then(|extra| extra.owner_conflict_kind)
    }

    pub fn new(
        phase: &'static str,
        stage: &'static str,
        talent: impl Into<String>,
        detail: impl Into<solstone_core_cli_copy::MessageDetail>,
    ) -> Self {
        let cause = detail.into();
        Self {
            phase,
            stage,
            talent: talent.into(),
            detail: cause.to_string(),
            detail_copy: cause.catalog_fields().is_some().then_some(cause),
            usage: None,
            degraded: None,
            extra: None,
        }
    }

    fn with_reason_code_override(mut self, code: &'static str) -> Self {
        if let Some(extra) = self.extra.as_mut() {
            extra.reason_code_override = Some(code);
        } else {
            self.extra = Some(Box::new(StageErrorExtra {
                day: String::new(),
                facet: None,
                owner_conflict_kind: None,
                reason_code_override: Some(code),
            }));
        }
        self
    }

    pub fn trust_lock_busy(
        phase: &'static str,
        stage: &'static str,
        talent: impl Into<String>,
        detail: impl Into<solstone_core_cli_copy::MessageDetail>,
    ) -> Self {
        Self::new(phase, stage, talent, detail).with_reason_code_override("trust_lock_busy")
    }

    pub fn unit_claimed(
        phase: &'static str,
        stage: &'static str,
        talent: impl Into<String>,
        detail: impl Into<solstone_core_cli_copy::MessageDetail>,
    ) -> Self {
        Self::new(phase, stage, talent, detail).with_reason_code_override("unit_claimed")
    }

    pub fn owner_conflict(
        identity: &solstone_core_journal_io::DailyUnitIdentity,
        stage: &'static str,
        kind: solstone_core_entity::ReviewOwnerConflictKind,
        detail: impl Into<solstone_core_cli_copy::MessageDetail>,
    ) -> Self {
        let cause = detail.into();
        Self {
            phase: "conflict",
            stage,
            talent: identity.name.clone(),
            detail: cause.to_string(),
            detail_copy: cause.catalog_fields().is_some().then_some(cause),
            usage: None,
            degraded: None,
            extra: Some(Box::new(StageErrorExtra {
                day: identity.day.clone(),
                facet: identity.facet.clone(),
                owner_conflict_kind: Some(kind.as_str()),
                reason_code_override: None,
            })),
        }
    }

    pub fn with_owner_conflict_kind(mut self, kind: &'static str) -> Self {
        if let Some(extra) = self.extra.as_mut() {
            extra.owner_conflict_kind = Some(kind);
        } else {
            self.extra = Some(Box::new(StageErrorExtra {
                day: String::new(),
                facet: None,
                owner_conflict_kind: Some(kind),
                reason_code_override: None,
            }));
        }
        self
    }

    pub fn with_identity(mut self, identity: &solstone_core_journal_io::DailyUnitIdentity) -> Self {
        self.talent = identity.name.clone();
        let kind = self.owner_conflict_kind();
        let reason_code_override = self
            .extra
            .as_ref()
            .and_then(|extra| extra.reason_code_override);
        self.extra = Some(Box::new(StageErrorExtra {
            day: identity.day.clone(),
            facet: identity.facet.clone(),
            owner_conflict_kind: kind,
            reason_code_override,
        }));
        self
    }
}

impl std::fmt::Display for StageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.display_in(solstone_core_cli_copy::ENGLISH))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RuntimeOutcome {
    Finished {
        output: String,
        disposition: CommitDisposition,
        usage: Option<Box<Value>>,
        degraded: Option<Box<Value>>,
        output_changed: Option<bool>,
    },
    Skipped {
        stage: String,
        talent: String,
        reason: String,
    },
    UnportedHook {
        hook: String,
        talent: String,
    },
    PrepareSkipped {
        talent: String,
        reason: String,
    },
    SchemaValidationFailed {
        talent: String,
        validation: Value,
    },
    PrepareFailed(prepare::PrepareFailure),
    StageFailed(StageError),
    GenerateRefused {
        error: StageError,
        response: Box<RefusedResponse>,
    },
    Cancelled,
}

/// Failure reasons whose deferral is governed by confidential-access or
/// attestation state rather than a per-unit retry hold.
pub fn is_deferred_hold_reason(reason: &str) -> bool {
    reason == "confidential_access_ended"
        || solstone_core_generate::is_attestation_family_reason(reason)
}

pub fn run_worker(_args: &[String], journal: &Path) -> ExitCode {
    let context = ExecutionContext {
        journal: journal.to_path_buf(),
    };
    let paths = match runtime_paths_from_current_executable() {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("talent runtime: {error}");
            return ExitCode::from(70);
        }
    };
    let generate = OneShotClient::sibling();
    let stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    run_lines(stdin, &mut stdout, &paths, &context, generate.as_ref());
    ExitCode::SUCCESS
}

#[cfg(all(test, unix, feature = "full-tests"))]
fn configure_generate_client(client: OneShotClient) -> OneShotClient {
    client.with_prefix_arguments(["generate".into()])
}

/// The installed talent, app and template roots beside the running executable.
pub fn runtime_paths_from_current_executable() -> Result<prepare::RuntimePaths, String> {
    resolve_runtime_paths().map_err(|error| error.to_string())
}

/// Preserve the diagnostic fields for a terminal that renders startup failures.
pub fn resolve_runtime_paths()
-> Result<prepare::RuntimePaths, solstone_core_cli_copy::MessageDetail> {
    use solstone_core_cli_copy::MessageDetail;
    let executable = std::env::current_exe().map_err(|error| {
        MessageDetail::message(
            "journal.cli.share.startup.runtime.current",
            [("error", &error)],
        )
    })?;
    let executable_dir = executable.parent().ok_or_else(|| {
        MessageDetail::message(
            "journal.cli.share.startup.runtime.parent",
            [("path", &executable.display())],
        )
    })?;
    runtime_paths_from_executable_dir(executable_dir)
}

pub(crate) fn runtime_paths_from_executable_dir(
    executable_dir: &Path,
) -> Result<prepare::RuntimePaths, solstone_core_cli_copy::MessageDetail> {
    let root = solstone_core_journal::resolve_installation_root_from_executable_dir(executable_dir)
        .ok_or_else(|| {
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.share.startup.runtime.root",
                [("path", &executable_dir.display())],
            )
        })?;
    Ok(prepare::RuntimePaths {
        talent_root: root.join("solstone/talent"),
        apps_root: root.join("solstone/apps"),
        templates_dir: root.join("solstone/think/templates"),
    })
}

fn run_lines(
    reader: impl BufRead,
    writer: &mut impl Write,
    paths: &prepare::RuntimePaths,
    context: &ExecutionContext,
    generate: Result<&OneShotClient, &solstone_core_generate::ClientError>,
) {
    for line in reader.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let request = match serde_json::from_str::<Value>(&line).and_then(|value| {
            value.as_object().cloned().ok_or_else(|| {
                serde_json::Error::io(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "request must be an object",
                ))
            })
        }) {
            Ok(request) => request,
            Err(error) => {
                emit(
                    writer,
                    json!({"event":"error", "terminal":true, "error": format!("invalid talent request: {error}")}),
                );
                continue;
            }
        };
        let talent = request
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned();
        let outcome = match generate {
            Ok(generate) => execute_request(
                request,
                paths,
                context,
                generate,
                writer,
                &solstone_core_generate::Cancellation::never(),
            ),
            Err(error) => RuntimeOutcome::StageFailed(StageError::new(
                "generate",
                "runtime",
                talent,
                format!("{error}"),
            )),
        };
        emit_outcome(writer, outcome);
    }
}

pub fn execute_request(
    request: Map<String, Value>,
    paths: &prepare::RuntimePaths,
    context: &ExecutionContext,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    writer: &mut impl Write,
    cancellation: &solstone_core_generate::Cancellation,
) -> RuntimeOutcome {
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    // An upgraded host may still receive a worker request admitted by its predecessor.
    if request.get("name").and_then(Value::as_str) == Some("daily_schedule") {
        return RuntimeOutcome::Cancelled;
    }
    if request.contains_key("lock_token") {
        return daily_execution::execute_with_paths(
            request,
            context,
            generate,
            writer,
            Some(paths),
            cancellation,
        );
    }
    let Some(value) = request.get("_work_unit") else {
        let outcome = execute_unclaimed(
            UnclaimedRequest {
                input: request,
                diagnostic_locale: None,
            },
            paths,
            context,
            generate,
            writer,
            cancellation,
            &mut None,
        );
        return if cancellation.is_cancelled() {
            RuntimeOutcome::Cancelled
        } else {
            outcome
        };
    };
    use solstone_core_system::work_retry::{self, Attempt, Unit};
    let refused = |error| {
        RuntimeOutcome::StageFailed(StageError::new("retry", "permission", "talent", error))
    };
    let unit: Unit = match serde_json::from_value(value.clone()) {
        Ok(unit) => unit,
        Err(error) => return refused(error.to_string()),
    };
    let expected_name = match &unit {
        Unit::Segment { talent, .. } | Unit::Activity { talent, .. } => talent,
        _ => return refused("invalid talent retry unit".into()),
    };
    if request.get("name").and_then(Value::as_str) != Some(expected_name.as_str())
        || request.get("day").and_then(Value::as_str) != Some(unit.day())
    {
        return refused("talent retry scope changed".into());
    }
    let scope_matches = match &unit {
        Unit::Segment {
            segment, stream, ..
        } => {
            request.get("segment").and_then(Value::as_str) == Some(segment.as_str())
                && request
                    .get("stream")
                    .and_then(Value::as_str)
                    .unwrap_or(solstone_core_journal_io::DEFAULT_STREAM)
                    == stream
        }
        Unit::Activity {
            facet, activity, ..
        } => {
            request.get("facet").and_then(Value::as_str) == Some(facet.as_str())
                && request
                    .get("activity")
                    .and_then(|v| v.get("id"))
                    .and_then(Value::as_str)
                    == Some(activity.as_str())
        }
        _ => false,
    };
    if !scope_matches {
        return refused("talent retry coordinates changed".into());
    }
    let _claim = match work_retry::execution_claim_typed(&context.journal, &unit) {
        Ok(claim) => claim,
        Err(work_retry::ExecutionClaimError::Busy(error)) => {
            return RuntimeOutcome::StageFailed(StageError::unit_claimed(
                "retry",
                "execution_claim",
                expected_name.clone(),
                error,
            ));
        }
        Err(work_retry::ExecutionClaimError::Failed(error)) => return refused(error),
    };
    let input = match work_retry::input::current(&context.journal, &unit) {
        Ok(input) => input,
        Err(error) => return refused(error),
    };
    let attempt: Option<Attempt> = match request
        .get("_work_retry")
        .cloned()
        .map(serde_json::from_value)
        .transpose()
    {
        Ok(attempt) => attempt,
        Err(error) => return refused(error.to_string()),
    };
    if let Some(attempt) = &attempt {
        if let Err(error) = work_retry::consume(
            &context.journal,
            &unit,
            attempt,
            &attempt.reason,
            &input,
            work_retry::DECLARED_FIXES,
        ) {
            return refused(error);
        }
    } else {
        match work_retry::read(&context.journal, &unit.id().unwrap_or_default()) {
            Ok(Some(record)) if record.held => {
                return refused("this talent is set aside until a new retry permission".into());
            }
            Err(error) => return refused(error),
            _ => {}
        }
    }
    let mut applicability_request = request.clone();
    applicability_request.remove(conditional_segment::DETECTION_INPUT_KEY);
    let mut conditional_binding = None;
    let outcome = execute_unclaimed(
        UnclaimedRequest {
            input: request,
            diagnostic_locale: None,
        },
        paths,
        context,
        generate,
        writer,
        cancellation,
        &mut conditional_binding,
    );
    if let Some(binding) = conditional_binding {
        applicability_request.insert(
            conditional_segment::DETECTION_INPUT_KEY.into(),
            Value::from(binding),
        );
    }
    if cancellation.is_cancelled() || matches!(outcome, RuntimeOutcome::Cancelled) {
        return RuntimeOutcome::Cancelled;
    }
    let failure = match &outcome {
        RuntimeOutcome::Finished { .. } => None,
        RuntimeOutcome::StageFailed(error) => Some(error.reason_code()),
        RuntimeOutcome::GenerateRefused { error, response } => Some(
            response
                .reason_code
                .as_ref()
                .map(ReasonCodeValue::as_wire)
                .filter(|code| !code.is_empty())
                .unwrap_or_else(|| error.reason_code()),
        ),
        RuntimeOutcome::SchemaValidationFailed { .. } => Some("schema_invalid"),
        RuntimeOutcome::Skipped { .. } | RuntimeOutcome::PrepareSkipped { .. }
            if conditional_segment::skip_is_applicable(
                &applicability_request,
                paths,
                context,
                &outcome,
            ) == Ok(true) =>
        {
            None
        }
        _ => Some("talent_unfinished"),
    };
    let local_trust_lock_busy = matches!(
        &outcome,
        RuntimeOutcome::StageFailed(error) if error.reason_code() == "trust_lock_busy"
    );
    if let Some(attempt) = attempt {
        let is_tracked_nongating = matches!(
            &unit,
            Unit::Segment { talent, .. }
                if solstone_core_system_health::SEGMENT_RETRY_TRACKED_NONGATING_TALENTS
                    .contains(&talent.as_str())
        );
        let finish_result = if is_tracked_nongating && local_trust_lock_busy {
            work_retry::finish_as_transient_retry_checked(
                &context.journal,
                &unit,
                &attempt,
                "trust_lock_busy",
                jiff::Timestamp::now().as_millisecond(),
                &|| crate::writers::check_cancellation(cancellation),
            )
        } else {
            work_retry::finish_checked(&context.journal, &unit, &attempt, failure, &|| {
                crate::writers::check_cancellation(cancellation)
            })
        };
        if let Err(error) = finish_result {
            return if cancellation.is_cancelled() {
                RuntimeOutcome::Cancelled
            } else {
                refused(error)
            };
        }
    } else if let Unit::Segment { ref talent, .. } = unit {
        if solstone_core_system_health::SEGMENT_RETRY_TRACKED_NONGATING_TALENTS
            .contains(&talent.as_str())
        {
            let retryable_capacity = matches!(
                &outcome,
                RuntimeOutcome::GenerateRefused { response, .. }
                    if response.retryable && failure == Some("local_capacity_exhausted")
            );
            let now_ms = jiff::Timestamp::now().as_millisecond();
            let result = match failure {
                None => work_retry::reconcile_accepted_checked(&context.journal, &unit, &|| {
                    crate::writers::check_cancellation(cancellation)
                }),
                Some(_) if local_trust_lock_busy => work_retry::record_transient_retry_checked(
                    &context.journal,
                    &unit,
                    &input,
                    "trust_lock_busy",
                    now_ms,
                    &|| crate::writers::check_cancellation(cancellation),
                )
                .map(|_| ()),
                Some(reason) if is_deferred_hold_reason(reason) => {
                    work_retry::postpone_pending_transient_retry_checked(
                        &context.journal,
                        &unit,
                        now_ms.saturating_add(900_000),
                        &|| crate::writers::check_cancellation(cancellation),
                    )
                }
                Some(_) if retryable_capacity => {
                    work_retry::postpone_pending_transient_retry_checked(
                        &context.journal,
                        &unit,
                        now_ms.saturating_add(120_000),
                        &|| crate::writers::check_cancellation(cancellation),
                    )
                }
                Some(reason) => work_retry::observe_held_checked(
                    &context.journal,
                    &unit,
                    reason,
                    &input,
                    &|| crate::writers::check_cancellation(cancellation),
                ),
            };
            if let Err(error) = result {
                return if cancellation.is_cancelled() {
                    RuntimeOutcome::Cancelled
                } else {
                    refused(error)
                };
            }
        } else if !failure.is_some_and(is_deferred_hold_reason)
            && let Err(error) = work_retry::record_floor_outcome_checked(
                &context.journal,
                &unit,
                &input,
                failure,
                jiff::Timestamp::now().as_millisecond(),
                &|| crate::writers::check_cancellation(cancellation),
            )
        {
            return if cancellation.is_cancelled() {
                RuntimeOutcome::Cancelled
            } else {
                refused(error)
            };
        }
    }
    outcome
}

/// Run a talent over a supplied transcript, with a language for its diagnostics.
/// There is no destination in this request and no event output.
pub fn execute_transcript(
    diagnostic_locale: &str,
    talent: &str,
    transcript: &str,
    paths: &prepare::RuntimePaths,
    context: &ExecutionContext,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    cancellation: &solstone_core_generate::Cancellation,
) -> RuntimeOutcome {
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    let input = Map::from_iter([
        ("name".to_owned(), Value::String(talent.to_owned())),
        (
            "transcript".to_owned(),
            Value::String(transcript.to_owned()),
        ),
    ]);
    let outcome = execute_unclaimed(
        UnclaimedRequest {
            input,
            diagnostic_locale: Some(diagnostic_locale),
        },
        paths,
        context,
        generate,
        &mut std::io::sink(),
        cancellation,
        &mut None,
    );
    if cancellation.is_cancelled() {
        RuntimeOutcome::Cancelled
    } else {
        outcome
    }
}

struct UnclaimedRequest<'a> {
    input: Map<String, Value>,
    diagnostic_locale: Option<&'a str>,
}

fn execute_unclaimed(
    request: UnclaimedRequest<'_>,
    paths: &prepare::RuntimePaths,
    context: &ExecutionContext,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    writer: &mut impl Write,
    cancellation: &solstone_core_generate::Cancellation,
    conditional_binding: &mut Option<String>,
) -> RuntimeOutcome {
    let mut validation_request = request.input.clone();
    let mut prepared = match prepare::prepare_in(
        request.diagnostic_locale,
        request.input,
        paths,
        context,
        prepare::PrepareMode::Execute,
    ) {
        Ok(prepared) => prepared,
        Err(_) if cancellation.is_cancelled() => return RuntimeOutcome::Cancelled,
        Err(error) => return RuntimeOutcome::PrepareFailed(error),
    };
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    // Only the runtime's bound observation can qualify this no-output receipt.
    // Never trust a caller's value, including one copied from an older use.
    let binding_key = conditional_segment::DETECTION_INPUT_KEY;
    validation_request.remove(binding_key);
    prepared.diagnostic_locale = request.diagnostic_locale.map(str::to_owned);
    prepared.config.remove(binding_key);
    if prepared.name == "entities:detection" && prepared.config.get("skip_reason").is_none() {
        match entities::detection::empty_skip_input_binding(&prepared, context) {
            Ok(Some((_, binding))) => {
                *conditional_binding = Some(binding.clone());
                validation_request.insert(binding_key.into(), Value::from(binding.clone()));
                prepared
                    .config
                    .insert(binding_key.into(), Value::from(binding));
            }
            Ok(None) => {}
            Err(error) => {
                return RuntimeOutcome::StageFailed(StageError::new(
                    "prepare",
                    "conditional_input",
                    &prepared.name,
                    error,
                ));
            }
        }
    }
    emit_start(writer, &prepared);
    if let Some(reason) = prepared.config.get("skip_reason").and_then(Value::as_str) {
        return conditional_segment::validate_skip(
            RuntimeOutcome::PrepareSkipped {
                talent: prepared.name.clone(),
                reason: reason.to_owned(),
            },
            &validation_request,
            paths,
            context,
        );
    }
    let talent_type = prepared
        .config
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !talent_type.is_empty() && talent_type != "generate" {
        return RuntimeOutcome::StageFailed(stage_error(
            "type",
            "runtime",
            &prepared,
            solstone_core_cli_copy::display_for(
                prepared.diagnostic_locale(),
                "journal.cli.share.provider.talent.type",
                [("kind", &talent_type)],
            ),
        ));
    }
    let hook = prepared
        .config
        .get("hook")
        .and_then(Value::as_object)
        .and_then(|hook| hook.get("pre").or_else(|| hook.get("post")))
        .and_then(Value::as_str);
    let Some(hook) = hook else {
        return generate_and_write(&mut prepared, context, generate, writer, None, cancellation);
    };
    let Some(stage) = resolve_hook(hook) else {
        return RuntimeOutcome::UnportedHook {
            hook: hook.to_owned(),
            talent: prepared.name.clone(),
        };
    };
    if let Some(gate) = stage.gate {
        match gate(&prepared, context) {
            Ok(GateDecision::Proceed) => {}
            Ok(GateDecision::Skip(reason)) => {
                return conditional_segment::validate_skip(
                    RuntimeOutcome::Skipped {
                        stage: hook.to_owned(),
                        talent: prepared.name.clone(),
                        reason,
                    },
                    &validation_request,
                    paths,
                    context,
                );
            }
            Err(error) => return RuntimeOutcome::StageFailed(error),
        }
    }
    let state = match stage.build {
        Some(build) => match build(&mut prepared, context, cancellation) {
            Ok(state) => state,
            Err(_) if cancellation.is_cancelled() => return RuntimeOutcome::Cancelled,
            Err(outcome) => return outcome,
        },
        None => PrePostState::None,
    };
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    if let Some(check) = stage.unavailable_before_generate
        && let Some(reason) = (check.select)(&state)
    {
        // No Generate call occurred, so a caller-supplied fitting receipt is not evidence.
        prepared.config.remove(INPUT_BUDGET_KEY);
        return finish_unavailable(
            reason,
            &mut prepared,
            (stage, &state, check.commit),
            context,
            writer,
            None,
            None,
            cancellation,
        );
    }
    if let Some(override_prompt) = stage.prompt_override
        && let Err(error) = override_prompt(&mut prepared, &state)
    {
        return RuntimeOutcome::StageFailed(error);
    }
    generate_and_write(
        &mut prepared,
        context,
        generate,
        writer,
        Some((stage, state)),
        cancellation,
    )
}

fn emit_start(writer: &mut impl Write, prepared: &PreparedTalent) {
    let mut event = Map::from_iter([
        ("event".to_owned(), json!("start")),
        ("name".to_owned(), json!(prepared.name)),
        (
            "prompt".to_owned(),
            prepared
                .config
                .get("prompt")
                .cloned()
                .unwrap_or(Value::Null),
        ),
        (
            "model".to_owned(),
            prepared.config.get("model").cloned().unwrap_or(Value::Null),
        ),
        (
            "provider".to_owned(),
            prepared
                .config
                .get("provider")
                .cloned()
                .unwrap_or(Value::Null),
        ),
    ]);
    if let Some(binding) = prepared
        .config
        .get(conditional_segment::DETECTION_INPUT_KEY)
    {
        event.insert(
            conditional_segment::DETECTION_INPUT_KEY.into(),
            binding.clone(),
        );
    }
    emit(writer, Value::Object(event));
}

#[cfg(test)]
pub(crate) fn execute_bounded_attempts<F, E>(
    request: &GenerateRequest,
    batch: Option<usize>,
    execute: F,
    emit_attempt: E,
) -> Result<GenerateResponse, RuntimeOutcome>
where
    F: FnMut(usize, &GenerateRequest) -> Result<GenerateResponse, StageError>,
    E: FnMut(Value),
{
    execute_logged_attempts(request, batch, false, execute, emit_attempt)
}

/// Bounded attempts. With `log_input`, a retry that sends a different request
/// than the one already logged (the compact screen retry) logs that request too.
pub(crate) fn execute_logged_attempts<F, E>(
    request: &GenerateRequest,
    batch: Option<usize>,
    log_input: bool,
    mut execute: F,
    mut emit_attempt: E,
) -> Result<GenerateResponse, RuntimeOutcome>
where
    F: FnMut(usize, &GenerateRequest) -> Result<GenerateResponse, StageError>,
    E: FnMut(Value),
{
    let schema_checked = request.json_schema.is_some();
    let mut retry_request = None;
    let mut last_response = None;
    for ordinal in 0..=VALIDATION_RETRY_ATTEMPTS {
        // Written before the model is asked, so a run that stops here reads as
        // a call that never returned, not as work that never reached the model.
        emit_attempt(json!({
            "event": "generate_call",
            "ordinal": ordinal,
            "batch": batch,
        }));
        let response = match execute(ordinal, retry_request.as_ref().unwrap_or(request)) {
            Ok(GenerateResponse::Cancelled) => return Err(RuntimeOutcome::Cancelled),
            Ok(response) => response,
            Err(error) => {
                emit_attempt(json!({
                    "event": "generate_attempt",
                    "terminal": false,
                    "ordinal": ordinal,
                    "batch": batch,
                    "status": "error",
                    "cause": "talent_stage_failed",
                    "retry": false,
                }));
                return Err(RuntimeOutcome::StageFailed(error));
            }
        };
        let cause = match &response {
            GenerateResponse::Generated(generated) => {
                if schema_checked && schema_validation_failed(generated.schema_validation.as_ref())
                {
                    Some("schema_validation_failed")
                } else {
                    None
                }
            }
            GenerateResponse::Refused(refused) => {
                refused.reason_code.as_ref().map(ReasonCodeValue::as_wire)
            }
            GenerateResponse::Cancelled => None,
        };
        let input_budget = match &response {
            GenerateResponse::Generated(generated) => generated.input_budget.as_ref(),
            _ => None,
        };
        let is_eligible = is_bounded_retry_eligible(&response, schema_checked);
        if is_eligible && ordinal < VALIDATION_RETRY_ATTEMPTS {
            if cause == Some("incomplete_json_length") {
                let compacted = if request.context == "screen" {
                    Some(compact_screen_retry(request))
                } else if request.json_output || request.json_schema.is_some() {
                    Some(compact_json_retry(request))
                } else {
                    None
                };
                if let Some(retry) = compacted {
                    if log_input && let Some(mut event) = generate_input_event(&retry, batch) {
                        event["ordinal"] = json!(ordinal + 1);
                        emit_attempt(event);
                    }
                    retry_request = Some(retry);
                }
            }
            emit_attempt(json!({
                "event": "generate_attempt",
                "terminal": false,
                "ordinal": ordinal,
                "batch": batch,
                "status": "retry_eligible",
                "cause": cause,
                "retry": true,
                "input_budget": input_budget,
            }));
            continue;
        }
        let status = if matches!(&response, GenerateResponse::Generated(_)) && cause.is_none() {
            "success"
        } else {
            "exhausted"
        };
        emit_attempt(json!({
            "event": "generate_attempt",
            "terminal": false,
            "ordinal": ordinal,
            "batch": batch,
            "status": status,
            "cause": cause,
            "retry": false,
            "input_budget": input_budget,
        }));
        last_response = Some(response);
        break;
    }
    Ok(last_response.expect("loop executed at least once"))
}

const COMPACT_JSON_RETRY_DIRECTIVE: &str = "The previous response reached the output ceiling before its JSON was complete. Return compact single-line JSON matching the schema with no indentation, extra whitespace, or rationale prose.";

/// Keep the source and reply ceiling intact. Only the existing length retry
/// changes shape; incomplete JSON is never repaired or published locally.
fn compact_screen_retry(request: &GenerateRequest) -> GenerateRequest {
    let mut retry = request.clone();
    let instruction = retry.system_instruction.get_or_insert_default();
    if !instruction.is_empty() {
        instruction.push_str("\n\n");
    }
    instruction.push_str(&format!(
        "The previous screen response ran out of output space before its JSON was complete. \
         Start again from the supplied source and return one complete JSON object with narrative \
         and entities. Aim for at most {} tokens for the whole object. \
         Use concise chronological paragraphs covering every distinct activity and significant \
         fact through the end of the segment. Preserve timestamps, people, decisions, key commands, \
         files, URLs, errors and outcomes. Consolidate repeated observations of the same activity; \
         summarize long excerpts instead of copying them. List each significant entity once with \
         a brief context, including the source's significant file paths and URLs. Use role mentioned \
         for every non-person entity and for people mentioned in text. Use attendee only for a \
         person visibly participating in a meeting or call. Preserve who did what, negation and \
         uncertainty. Do not invent outcomes \
         or omit later activity to save space. Keep the required schema and voice. \
         Return compact single-line JSON with no extra whitespace or indentation.",
        request.max_output_tokens / 2
    ));
    retry
}

/// Schema-agnostic compact-JSON retry for non-`screen` JSON talents that hit
/// `incomplete_json_length`. Keeps input contents, schema, temperature, and
/// output ceiling intact; checks idempotency strictly against
/// [`COMPACT_JSON_RETRY_DIRECTIVE`] so an attempt-0 compact output hint never
/// suppresses the retry recovery instruction.
fn compact_json_retry(request: &GenerateRequest) -> GenerateRequest {
    let mut retry = request.clone();
    let existing = retry
        .system_instruction
        .as_deref()
        .map(str::trim_end)
        .unwrap_or("");
    if existing.contains(COMPACT_JSON_RETRY_DIRECTIVE) {
        return retry;
    }
    let next = if existing.is_empty() {
        COMPACT_JSON_RETRY_DIRECTIVE.to_owned()
    } else {
        format!("{existing}\n\n{COMPACT_JSON_RETRY_DIRECTIVE}")
    };
    retry.system_instruction = Some(next);
    retry
}

type GeneratedTalentResponse = (String, Option<Box<Value>>, Option<Box<Value>>);

/// Runtime-owned config key carrying a clipped request's input budget.
pub(crate) const INPUT_BUDGET_KEY: &str = "input_budget";

#[allow(clippy::too_many_arguments)]
fn finish_unavailable(
    reason: &str,
    prepared: &mut PreparedTalent,
    stage_state: (
        &'static contract::StageSpec,
        &PrePostState,
        contract::UnavailableCommitFn,
    ),
    context: &ExecutionContext,
    writer: &mut impl Write,
    usage: Option<Box<Value>>,
    degraded: Option<Box<Value>>,
    cancellation: &solstone_core_generate::Cancellation,
) -> RuntimeOutcome {
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    let (stage, state, callback) = stage_state;
    let plan = match callback(reason, prepared, state) {
        Ok(plan) => plan,
        Err(error) => return RuntimeOutcome::StageFailed(error),
    };
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    let disposition = match stage.writes_as_intent {
        Some(apply) => match apply(plan, context, prepared, cancellation) {
            Ok(disposition) => disposition,
            Err(_) if cancellation.is_cancelled() => return RuntimeOutcome::Cancelled,
            Err(error) => return RuntimeOutcome::StageFailed(error),
        },
        None => {
            return RuntimeOutcome::StageFailed(stage_error(
                "write",
                "runtime",
                prepared,
                "missing writes_as_intent for unavailable commit",
            ));
        }
    };
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    if !matches!(
        reason,
        "zero_slots"
            | "no_candidates"
            | "inline_sense_detection"
            | crate::weekly_reflection::ALL_KEPT
            | crate::weekly_reflection::SINGLE_CHOICE
    ) {
        emit(
            writer,
            json!({"event":"unavailable_selection","trigger": reason}),
        );
    }
    RuntimeOutcome::Finished {
        output: String::new(),
        disposition,
        usage,
        degraded,
        output_changed: None,
    }
}

fn generate_response(
    prepared: &mut PreparedTalent,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    writer: &mut impl Write,
) -> Result<GeneratedTalentResponse, RuntimeOutcome> {
    // These receipts belong to this execution, never to a caller-supplied value.
    prepared.config.remove(INPUT_BUDGET_KEY);
    prepared.config.remove(story::INPUT_WHOLE_KEY);
    if let Some(event) = prepared.terminal_reading.take() {
        emit(writer, event);
    }
    if let Some(event) = prepared.participation_floor.take() {
        emit(writer, event);
    }
    if let Some(event) = prepared.floor_reading_event.take() {
        emit(writer, event);
    }
    let timeout =
        prepare::mobile_local_timeout(&prepared.config, &prepared.name).map_err(|error| {
            RuntimeOutcome::StageFailed(stage_error(
                "generate",
                "runtime",
                prepared,
                error.to_string(),
            ))
        })?;
    let generate = MobileLocalTimeoutExecutor {
        inner: generate,
        timeout: if cfg!(any(target_os = "android", target_os = "ios")) {
            timeout
        } else {
            None
        },
    };
    native_generate_response(prepared, &generate, writer)
}

struct MobileLocalTimeoutExecutor<'a> {
    inner: &'a dyn solstone_core_generate::GenerateExecutor,
    timeout: Option<std::time::Duration>,
}

impl solstone_core_generate::GenerateExecutor for MobileLocalTimeoutExecutor<'_> {
    fn execute(
        &self,
        request: &GenerateRequest,
    ) -> Result<GenerateResponse, solstone_core_generate::ClientError> {
        match self.timeout {
            Some(timeout) => self
                .inner
                .execute_with_mobile_local_timeout(request, timeout),
            None => self.inner.execute(request),
        }
    }
}

/// A request fitted to the served window may have dropped the oldest input.
/// Keep that fact beside the output so a writer can say its result is partial.
/// Only the fitter drops input, and it reports every drop.
pub(crate) fn record_input_budget(prepared: &mut PreparedTalent, budget: Option<&Value>) {
    prepared.story_input_used = prepared.story_input_fitted
        || budget
            .and_then(|budget| budget.get("used_overflow_text"))
            .and_then(Value::as_bool)
            == Some(true);
    if prepared.story_input_used
        && let Some(candidate) = &prepared.story_input
    {
        match &candidate.product_spelling_view {
            Some(view) => {
                prepared
                    .config
                    .insert(product_names::VIEW_KEY.into(), view.clone());
            }
            None => {
                prepared.config.remove(product_names::VIEW_KEY);
            }
        }
    }
    // The reading left text out before any fitting, so a result from it says so
    // even when the reading itself fit.
    if budget
        .and_then(|budget| budget.get("used_overflow_text"))
        .and_then(Value::as_bool)
        == Some(true)
        && let Some(reading) = prepared.floor_reading.as_ref().map(|r| r.input_budget())
    {
        // Fitting can still have cut the reading on a server that counts it higher.
        let fitted = budget
            .filter(|budget| budget.get("clipped").and_then(Value::as_bool) == Some(true))
            .cloned();
        match (reading, fitted) {
            (Some(mut reading), Some(fitted)) => {
                for key in ["dropped_entries", "dropped_chars"] {
                    let total = reading.get(key).and_then(Value::as_u64).unwrap_or(0)
                        + fitted.get(key).and_then(Value::as_u64).unwrap_or(0);
                    reading[key] = json!(total);
                }
                prepared.config.insert(INPUT_BUDGET_KEY.to_owned(), reading);
            }
            (Some(reading), None) | (None, Some(reading)) => {
                prepared.config.insert(INPUT_BUDGET_KEY.to_owned(), reading);
            }
            (None, None) => {
                prepared.config.remove(INPUT_BUDGET_KEY);
            }
        }
        return;
    }
    let clipped = budget.map(|budget| budget.get("clipped").and_then(Value::as_bool));
    if let (Some(budget), Some(Some(true))) = (budget, clipped) {
        prepared
            .config
            .insert(INPUT_BUDGET_KEY.to_owned(), budget.clone());
    } else if matches!(clipped, None | Some(Some(false))) {
        prepared
            .config
            .insert(story::INPUT_WHOLE_KEY.to_owned(), Value::Bool(true));
    }
}

fn native_generate_response(
    prepared: &mut PreparedTalent,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    writer: &mut impl Write,
) -> Result<GeneratedTalentResponse, RuntimeOutcome> {
    let _ = prepared.config.remove(INPUT_BUDGET_KEY);
    let _ = prepared.config.remove(story::INPUT_WHOLE_KEY);
    prepared.story_input_used = prepared.story_input_fitted;
    if let Some(event) = product_names::event(&prepared.config) {
        emit(writer, event);
    }
    let tracking = usage::TrackingExecutor::new(generate);
    match screen_batch::generate_if_needed(prepared, &tracking, Some(writer)) {
        Some(Ok(response)) => {
            let text = verified_product_quotes(prepared, &response.text, writer)?;
            record_input_budget(prepared, response.input_budget.as_ref());
            Ok((text, tracking.usage(), None))
        }
        Some(Err(mut outcome)) => {
            if let RuntimeOutcome::StageFailed(error)
            | RuntimeOutcome::GenerateRefused { error, .. } = &mut outcome
            {
                error.usage = tracking.usage();
            }
            Err(outcome)
        }
        None => {
            let request = generate_request(prepared).map_err(|detail| {
                RuntimeOutcome::StageFailed(stage_error("generate", "runtime", prepared, detail))
            })?;
            let log_input = prepared.name == "pulse" || prepared.log_generate_input;
            if log_input {
                emit_generate_input(writer, &request, None);
            }
            let response = execute_logged_attempts(
                &request,
                None,
                log_input,
                |_attempt, request| {
                    let response = generate.execute(request).map_err(|error| {
                        stage_error(
                            "generate",
                            "runtime",
                            prepared,
                            client_diagnostics::describe(&error, prepared.diagnostic_locale()),
                        )
                    })?;
                    Ok(response)
                },
                |event| emit(writer, event),
            )?;
            match response {
                GenerateResponse::Cancelled => Err(RuntimeOutcome::Cancelled),
                GenerateResponse::Generated(response) => {
                    if prepared.config.contains_key("json_schema")
                        && schema_validation_failed(response.schema_validation.as_ref())
                    {
                        return Err(RuntimeOutcome::SchemaValidationFailed {
                            talent: prepared.name.clone(),
                            validation: response.schema_validation.clone().unwrap_or(Value::Null),
                        });
                    }
                    record_input_budget(prepared, response.input_budget.as_ref());
                    if prepared.story_input_used
                        && let Some(candidate) = &prepared.story_input
                    {
                        emit(
                            writer,
                            json!({"event":"story_input","projection":candidate.metadata}),
                        );
                        if let Some(event) = product_names::event(&prepared.config) {
                            emit(writer, event);
                        }
                    }
                    let text = verified_product_quotes(prepared, &response.text, writer)?;
                    let usage = if response.usage.is_null() {
                        None
                    } else {
                        Some(Box::new(response.usage.clone()))
                    };
                    Ok((text, usage, None))
                }
                GenerateResponse::Refused(response) => Err(RuntimeOutcome::GenerateRefused {
                    error: stage_error("generate", "runtime", prepared, response.detail.clone()),
                    response: Box::new(response),
                }),
            }
        }
    }
}

/// Keep only product-name quotes the source supports, as every native result does.
pub(crate) fn verified_product_quotes(
    prepared: &PreparedTalent,
    text: &str,
    writer: &mut impl Write,
) -> Result<String, RuntimeOutcome> {
    let checked = match product_names::verify(prepared, text) {
        Ok(checked) => checked,
        Err(detail) => {
            emit(writer, json!({"event":"product_quote_gap","detail":detail}));
            return Err(RuntimeOutcome::StageFailed(stage_error(
                "generate",
                "product_quote",
                prepared,
                detail,
            )));
        }
    };
    if !checked.bindings.is_empty() {
        emit(
            writer,
            json!({"event":"product_quote_bindings","bindings":checked.bindings}),
        );
    }
    for gap in checked.gaps {
        emit(writer, gap);
    }
    Ok(checked.text)
}

/// A second answer to a request that said what was wrong with the first.
struct SecondAnswer {
    text: String,
    degraded: Option<Box<Value>>,
    input_budget: Option<Value>,
}

impl SecondAnswer {
    /// Put this answer in the first one's place: its text and what degraded it.
    /// What was left out of the request belongs to the answer it gave.
    fn stand(self, prepared: &mut PreparedTalent) -> (String, Option<Box<Value>>) {
        match self.input_budget {
            Some(budget) => prepared.config.insert(INPUT_BUDGET_KEY.to_owned(), budget),
            None => prepared.config.remove(INPUT_BUDGET_KEY),
        };
        (self.text, self.degraded)
    }
}

/// Ask once more, with `correction` after the instruction the model reads.
/// `usage` becomes that of both calls. `None` is a call that gave no answer,
/// and `Err` a run that was cancelled.
fn ask_again(
    prepared: &PreparedTalent,
    correction: &str,
    usage: &mut Option<Box<Value>>,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    writer: &mut impl Write,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<Option<SecondAnswer>, RuntimeOutcome> {
    let mut corrected = prepared.clone();
    for field in ["user_instruction", "prompt"] {
        if let Some(Value::String(text)) = corrected.config.get_mut(field)
            && !text.trim().is_empty()
        {
            text.push_str(correction);
            break;
        }
    }
    let again = generate_response(&mut corrected, generate, writer);
    if cancellation.is_cancelled() || matches!(again, Err(RuntimeOutcome::Cancelled)) {
        return Err(RuntimeOutcome::Cancelled);
    }
    let second_usage = match &again {
        Ok((_, usage, _)) => usage.as_deref(),
        Err(RuntimeOutcome::StageFailed(error) | RuntimeOutcome::GenerateRefused { error, .. }) => {
            error.usage.as_deref()
        }
        Err(_) => None,
    };
    *usage = usage::of_both(usage.as_deref(), second_usage);
    Ok(again.ok().map(|(text, _, degraded)| SecondAnswer {
        text,
        degraded,
        input_budget: corrected.config.remove(INPUT_BUDGET_KEY),
    }))
}

pub(crate) fn generate_and_write(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
    generate: &dyn solstone_core_generate::GenerateExecutor,
    writer: &mut impl Write,
    stage: Option<(&'static contract::StageSpec, PrePostState)>,
    cancellation: &solstone_core_generate::Cancellation,
) -> RuntimeOutcome {
    let (response, mut usage, mut degraded) = match generate_response(prepared, generate, writer) {
        Ok(response) => {
            if cancellation.is_cancelled() {
                return RuntimeOutcome::Cancelled;
            }
            response
        }
        Err(outcome) => {
            if cancellation.is_cancelled() {
                return RuntimeOutcome::Cancelled;
            }
            if let Some((stage, state)) = stage
                && let Some(callback) = stage.unavailable_commit
            {
                let mapped_reason = match &outcome {
                    RuntimeOutcome::SchemaValidationFailed { .. } => {
                        Some(("schema_exhausted".to_owned(), None, None))
                    }
                    RuntimeOutcome::GenerateRefused { error, response } => {
                        let wire = response
                            .reason_code
                            .as_ref()
                            .map(ReasonCodeValue::as_wire)
                            .unwrap_or("");
                        Some((
                            format!("refused:{wire}"),
                            error.usage.clone(),
                            error.degraded.clone(),
                        ))
                    }
                    RuntimeOutcome::StageFailed(err)
                        if err.phase == "generate" && err.stage == "runtime" =>
                    {
                        Some((
                            "transport".to_owned(),
                            err.usage.clone(),
                            err.degraded.clone(),
                        ))
                    }
                    _ => None,
                };
                if let Some((reason, u, d)) = mapped_reason {
                    return finish_unavailable(
                        &reason,
                        prepared,
                        (stage, &state, callback),
                        context,
                        writer,
                        u,
                        d,
                        cancellation,
                    );
                }
            }
            return outcome;
        }
    };
    if cancellation.is_cancelled() {
        return RuntimeOutcome::Cancelled;
    }
    let response =
        sense_grounding::ground(prepared, &context.journal, &response).unwrap_or(response);
    let response = sense_idle::enforce(prepared, &context.journal, &response).unwrap_or(response);
    let response = sense_redaction::scrub(prepared, &response).unwrap_or(response);
    let mut response = response;
    if let Some((stage, state)) = &stage
        && matches!(stage.stage, contract::StageId::ExperienceCompose)
        && let PrePostState::ExperienceCompose(compose_state) = state
        && let Ok(raw_val) = serde_json::from_str::<Value>(&response)
    {
        use experiences::compose::{ComposeDraft, build_corrective_retry_suffix};
        let packet = &compose_state.packet;
        let first = ComposeDraft::read(&raw_val, packet);
        if first.audit.needs_retry {
            let correction = build_corrective_retry_suffix(&first.audit, &packet.owner.preferred);
            let again = match ask_again(
                prepared,
                &correction,
                &mut usage,
                generate,
                writer,
                cancellation,
            ) {
                Ok(again) => again,
                Err(outcome) => return outcome,
            };
            if let Some(again) = again
                && let Ok(raw_val) = serde_json::from_str::<Value>(&again.text)
                && first.gives_way_to(&ComposeDraft::read(&raw_val, packet))
            {
                (response, degraded) = again.stand(prepared);
            }
        }
    }
    if let Some((_, PrePostState::Pulse(state))) = &stage
        && let Some(said) = pulse::refused(&response, state)
    {
        emit(writer, pulse::refusal_event(0, &said, &response));
        let again = match ask_again(
            prepared,
            &pulse::correction(&said),
            &mut usage,
            generate,
            writer,
            cancellation,
        ) {
            Ok(again) => again,
            Err(outcome) => return outcome,
        };
        // Without a better second answer the first stays refused, and its
        // commit leaves the day's last account where it is.
        if let Some(again) = again {
            if let Some(said) = pulse::refused(&again.text, state) {
                emit(writer, pulse::refusal_event(1, &said, &again.text));
            } else if pulse::is_account(&again.text) {
                (response, degraded) = again.stand(prepared);
            }
        }
    }
    if let Some((stage, state)) = stage {
        if let Some(callback) = stage.unavailable_commit
            && prepared
                .config
                .get(INPUT_BUDGET_KEY)
                .and_then(|b| b.get("clipped"))
                .and_then(Value::as_bool)
                == Some(true)
        {
            return finish_unavailable(
                "clipped",
                prepared,
                (stage, &state, callback),
                context,
                writer,
                usage,
                degraded,
                cancellation,
            );
        }
        let disposition;
        let mut output_changed = None;
        if let Some(commit) = stage.commit {
            let parsed = match (commit.parse)(&response, prepared, &state) {
                Ok(parsed) => parsed,
                Err(error) if matches!(stage.stage, contract::StageId::Story) => {
                    // An empty body and other parse refusals do not
                    // mutate the activity. This is a finish with
                    // RejectedNoMutation, not StageFailed, so think-cli
                    // records talent.complete and health/fail-rate that key
                    // on talent.fail do not see it. It is marked degraded so
                    // the day index and Health still show the activity was
                    // left without a story.
                    let degraded = degraded.or_else(|| {
                        let output_tokens = usage
                            .as_deref()
                            .and_then(|usage| usage.get("output_tokens"))
                            .cloned()
                            .unwrap_or(Value::Null);
                        Some(Box::new(json!({
                            "reason": "story_rejected",
                            "detail": error.detail,
                            "output_tokens": output_tokens,
                        })))
                    });
                    return RuntimeOutcome::Finished {
                        output: response,
                        disposition: CommitDisposition::RejectedNoMutation,
                        usage,
                        degraded,
                        output_changed: None,
                    };
                }
                Err(mut error) => {
                    if error.usage.is_none() {
                        error.usage = usage;
                    }
                    if error.degraded.is_none() {
                        error.degraded = degraded;
                    }
                    return RuntimeOutcome::StageFailed(error);
                }
            };
            let plan = match (commit.commit)(parsed, prepared, &state) {
                Ok(plan) => plan,
                Err(mut error) => {
                    if error.usage.is_none() {
                        error.usage = usage;
                    }
                    if error.degraded.is_none() {
                        error.degraded = degraded;
                    }
                    return RuntimeOutcome::StageFailed(error);
                }
            };
            if cancellation.is_cancelled() {
                return RuntimeOutcome::Cancelled;
            }
            disposition = match stage.writes_as_intent {
                Some(apply) => match apply(plan, context, prepared, cancellation) {
                    Ok(value) => value,
                    Err(_) if cancellation.is_cancelled() => return RuntimeOutcome::Cancelled,
                    Err(mut error) => {
                        if error.usage.is_none() {
                            error.usage = usage;
                        }
                        if error.degraded.is_none() {
                            error.degraded = degraded;
                        }
                        return RuntimeOutcome::StageFailed(error);
                    }
                },
                None => CommitDisposition::CommittedNoOutput,
            };
        } else {
            disposition = match writers::write_output_if_configured_cancellable(
                prepared,
                context,
                &response,
                cancellation,
            ) {
                Ok(changed) => {
                    output_changed = Some(changed);
                    if changed
                        && let Some(path) =
                            prepared.config.get("output_path").and_then(Value::as_str)
                    {
                        let path = Path::new(path);
                        let full = if path.is_absolute() {
                            path.to_path_buf()
                        } else {
                            context.journal.join(path)
                        };
                        let attempt = solstone_core_indexer_store::attempt_saved_publication(
                            &context.journal,
                            &full,
                            |j, p| {
                                solstone_core_indexer_store::todo::enqueue_path(j, p)
                                    .map_err(|e| e.to_string())
                            },
                        );
                        emit_index_enqueue(writer, &attempt);
                    }
                    CommitDisposition::Written
                }
                Err(_) if cancellation.is_cancelled() => return RuntimeOutcome::Cancelled,
                Err(error) => {
                    let mut err = stage_error("write", "runtime", prepared, error);
                    err.usage = usage;
                    err.degraded = degraded;
                    return RuntimeOutcome::StageFailed(err);
                }
            };
        }
        let output = match stage.output_override {
            Some(override_output) => match override_output(&response, prepared, &state) {
                Ok(output) => output,
                Err(mut error) => {
                    if error.usage.is_none() {
                        error.usage = usage;
                    }
                    if error.degraded.is_none() {
                        error.degraded = degraded;
                    }
                    return RuntimeOutcome::StageFailed(error);
                }
            },
            None => response,
        };
        if cancellation.is_cancelled() {
            return RuntimeOutcome::Cancelled;
        }
        return RuntimeOutcome::Finished {
            output: partial_input::output(&output, prepared),
            disposition,
            usage,
            degraded: partial_input::degraded(prepared, degraded),
            output_changed,
        };
    }
    match writers::write_output_if_configured_cancellable(
        prepared,
        context,
        &response,
        cancellation,
    ) {
        Ok(changed) => {
            if changed
                && let Some(path) = prepared.config.get("output_path").and_then(Value::as_str)
            {
                let path = Path::new(path);
                let full = if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    context.journal.join(path)
                };
                let attempt = solstone_core_indexer_store::attempt_saved_publication(
                    &context.journal,
                    &full,
                    |j, p| {
                        solstone_core_indexer_store::todo::enqueue_path(j, p)
                            .map_err(|e| e.to_string())
                    },
                );
                emit_index_enqueue(writer, &attempt);
            }
            if cancellation.is_cancelled() {
                return RuntimeOutcome::Cancelled;
            }
            RuntimeOutcome::Finished {
                output: partial_input::output(&response, prepared),
                disposition: CommitDisposition::Written,
                usage,
                degraded: partial_input::degraded(prepared, degraded),
                output_changed: Some(changed),
            }
        }
        Err(_) if cancellation.is_cancelled() => RuntimeOutcome::Cancelled,
        Err(error) => {
            let mut err = stage_error("write", "runtime", prepared, error);
            err.usage = usage;
            err.degraded = degraded;
            RuntimeOutcome::StageFailed(err)
        }
    }
}

pub(crate) const VALIDATION_RETRY_ATTEMPTS: usize = 1;

pub(crate) fn is_bounded_retry_eligible(response: &GenerateResponse, schema_checked: bool) -> bool {
    match response {
        GenerateResponse::Generated(response) => {
            schema_checked && schema_validation_failed(response.schema_validation.as_ref())
        }
        GenerateResponse::Refused(response) => {
            response.reason_code.as_ref().map(ReasonCodeValue::as_wire)
                == Some("incomplete_json_length")
        }
        GenerateResponse::Cancelled => false,
    }
}

pub(crate) fn schema_validation_failed(validation: Option<&Value>) -> bool {
    validation.is_some_and(|validation| {
        validation.get("valid") == Some(&Value::Bool(false))
            || validation
                .get("errors")
                .and_then(Value::as_array)
                .is_some_and(|errors| !errors.is_empty())
    })
}

pub(crate) fn ordinary_text_parts(config: &Map<String, Value>) -> Vec<String> {
    if let Some(messages) = config.get("messages").and_then(Value::as_array) {
        return messages
            .iter()
            .filter_map(|message| message.get("content").and_then(Value::as_str))
            .map(str::to_owned)
            .collect();
    }
    ["transcript", "user_instruction", "prompt"]
        .into_iter()
        .filter_map(|key| config.get(key).and_then(Value::as_str))
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Every text part a talent's model request carries, in order.
pub(crate) fn model_text_parts(config: &Map<String, Value>) -> Vec<String> {
    let mut parts = ordinary_text_parts(config);
    if !parts.is_empty()
        && let Some(text) = config.get("_daily_location_text").and_then(Value::as_str)
    {
        parts.push(text.to_owned());
    }
    parts
}

pub(crate) fn generate_contents(prepared: &PreparedTalent) -> Vec<ContentPart> {
    let mut parts = model_text_parts(&prepared.config);
    if let Some(view) = product_names::model_text(&prepared.config)
        && prepared.config.get("messages").is_none()
        && !parts.is_empty()
    {
        parts[0] = view.to_owned();
    }
    if parts.is_empty() {
        return vec![ContentPart::Text {
            text: "No input provided.".to_owned(),
        }];
    }
    // Fitting may trim only the first part. Without a transcript, reserve that
    // position so instructions (including any embedded context) stay intact.
    if prepared
        .config
        .get("messages")
        .and_then(Value::as_array)
        .is_none()
        && prepared
            .config
            .get("transcript")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        parts.insert(0, String::new());
    }
    parts
        .into_iter()
        .map(|text| ContentPart::Text { text })
        .collect()
}

// Persist the assembled talent input alongside this run. The generate worker may
// subsequently fit the request to a provider's limits; this is not a wire trace.
pub(crate) fn emit_generate_input(
    writer: &mut (impl Write + ?Sized),
    request: &GenerateRequest,
    batch: Option<usize>,
) {
    if let Some(event) = generate_input_event(request, batch) {
        emit(writer, event);
    }
}

fn generate_input_event(request: &GenerateRequest, batch: Option<usize>) -> Option<Value> {
    let encoded = solstone_core_generate::encode_one_shot_request(request).ok()?;
    let input = serde_json::from_str::<Value>(&encoded).ok()?;
    let mut event =
        json!({"event": "generate_input", "boundary": "talent_to_generate", "input": input});
    if let Some(batch) = batch {
        event["batch"] = json!(batch);
    }
    Some(event)
}

/// The generate request for a talent. Its output budget is the talent's own
/// declared `max_output_tokens`, which config validation requires; there is no
/// default to fall back on.
fn generate_request(prepared: &PreparedTalent) -> Result<GenerateRequest, String> {
    native_generate_request(prepared)
}

fn native_generate_request(prepared: &PreparedTalent) -> Result<GenerateRequest, String> {
    let locale = prepared.diagnostic_locale();
    let max_output_tokens = prepared
        .config
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .filter(|tokens| *tokens > 0)
        .ok_or_else(|| {
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.share.provider.talent.tokens",
                [("talent", &prepared.name)],
            )
        })?;
    let timeout_s = match prepared.config.get("timeout_s") {
        None | Some(Value::Null) => None,
        Some(value) => {
            let seconds = value.as_f64().ok_or_else(|| {
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.share.provider.talent.timeout.numeric",
                    [("talent", &prepared.name)],
                )
            })?;
            // Keep existing nonpositive wire behavior. Positive values must fit
            // the transport's Duration before they can reach its conversion.
            if seconds > 0.0 && std::time::Duration::try_from_secs_f64(seconds).is_err() {
                return Err(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.share.provider.talent.timeout.range",
                    [("talent", &prepared.name)],
                ));
            }
            Some(seconds)
        }
    };
    let (system_instruction, contents) = match &prepared.framed_request {
        Some(framed) => (
            Some(framed.system_instruction.clone()),
            vec![ContentPart::Text {
                text: framed.text.clone(),
            }],
        ),
        None => (None, generate_contents(prepared)),
    };
    Ok(GenerateRequest {
        id: None,
        // A transaction segment uses the Sense scheduler but only classifies merchants.
        context: if prepared.transaction.is_some() {
            "transactions".to_owned()
        } else {
            prepared.name.clone()
        },
        contents,
        // A packet fitted at preparation is already the input.
        overflow_text: prepared
            .story_input
            .as_ref()
            .filter(|_| !prepared.story_input_fitted)
            .map(|candidate| candidate.model_transcript().to_owned())
            .or_else(|| {
                prepared
                    .floor_reading
                    .as_ref()
                    .map(|reading| reading.text.clone())
            }),
        system_instruction,
        temperature: prepared
            .config
            .get("temperature")
            .and_then(Value::as_f64)
            .unwrap_or(0.3),
        max_output_tokens,
        timeout_s,
        json_output: prepared.config.contains_key("json_schema"),
        json_schema: prepared.config.get("json_schema").cloned(),
        attempt_index: 0,
        exclusive_admission: false,
        transport_retries: None,
    })
}

/// The fields of a talent's config that hold its request's text.
const TEXT_FIELDS: [&str; 3] = ["user_instruction", "transcript", "prompt"];

pub fn apply_template_vars(config: &mut Map<String, Value>, values: &Map<String, Value>) {
    let mut vars = BTreeMap::new();
    for (key, value) in values {
        let value = value_to_string(value);
        vars.insert(key.clone(), value.clone());
        vars.insert(python_capitalize(key), python_capitalize(&value));
    }
    for field in TEXT_FIELDS {
        if let Some(Value::String(value)) = config.get_mut(field) {
            *value = solstone_core_talent_cli::safe_substitute(value, &vars);
        }
    }
}

fn python_capitalize(value: &str) -> String {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };
    first
        .to_uppercase()
        .chain(characters.flat_map(char::to_lowercase))
        .collect()
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        _ => value.to_string(),
    }
}

pub fn stage_error(
    phase: &'static str,
    stage: &'static str,
    prepared: &PreparedTalent,
    detail: impl Into<solstone_core_cli_copy::MessageDetail>,
) -> StageError {
    StageError::new(phase, stage, prepared.name.clone(), detail)
}

fn emit(writer: &mut (impl Write + ?Sized), event: Value) {
    let _ = serde_json::to_writer(&mut *writer, &event);
    let _ = writer.write_all(b"\n");
}

pub(crate) fn emit_index_enqueue(
    writer: &mut (impl Write + ?Sized),
    attempt: &solstone_core_indexer_store::SavedPublicationAttempt,
) {
    emit(
        writer,
        json!({
            "event": "index.enqueue",
            "path": attempt.path,
            "outcome": attempt.outcome.as_str(),
            "warnings": attempt.warnings,
            "cause": attempt.cause,
        }),
    );
}

pub fn emit_outcome(writer: &mut impl Write, outcome: RuntimeOutcome) {
    match outcome {
        RuntimeOutcome::Finished {
            output,
            disposition,
            usage,
            degraded,
            output_changed,
        } => {
            let mut event = json!({
                "event": "finish",
                "output": output,
                "disposition": format!("{disposition:?}"),
            });
            if let Some(usage) = usage {
                event["usage"] = *usage;
            }
            if let Some(degraded) = degraded {
                event["degraded"] = *degraded;
            }
            if let Some(output_changed) = output_changed {
                event["output_changed"] = serde_json::Value::Bool(output_changed);
            }
            emit(writer, event);
        }
        RuntimeOutcome::Skipped {
            stage,
            talent,
            reason,
        } => emit(
            writer,
            json!({"event":"finish", "stage":stage, "name":talent, "skip_reason":reason}),
        ),
        RuntimeOutcome::UnportedHook { hook, talent } => emit(
            writer,
            json!({"event":"error", "terminal":true, "name":talent, "error":format!("unported talent hook: {hook}"), "reason_code":"unported_talent_hook"}),
        ),
        RuntimeOutcome::PrepareSkipped { talent, reason } => emit(
            writer,
            json!({"event":"finish", "name":talent, "skip_reason":reason}),
        ),
        RuntimeOutcome::SchemaValidationFailed { talent, validation } => emit(
            writer,
            json!({"event":"error", "terminal":true, "name":talent, "error":"talent output failed schema validation", "schema_validation":validation, "reason_code":"schema_validation_failed", "retryable":false}),
        ),
        RuntimeOutcome::PrepareFailed(error) => emit(
            writer,
            json!({"event":"error", "terminal":true, "error":error.to_string(), "reason_code":"talent_prepare_failed"}),
        ),
        RuntimeOutcome::StageFailed(error) => {
            let mut event = json!({
                "event": "error",
                "terminal": true,
                "name": error.talent,
                "error": error.to_string(),
                "reason_code": error.reason_code(),
            });
            if !error.day().is_empty() {
                event["day"] = json!(error.day());
            }
            if let Some(facet) = error.facet() {
                event["facet"] = json!(facet);
            }
            if let Some(kind) = error.owner_conflict_kind() {
                event["owner_conflict_kind"] = json!(kind);
            }
            if let Some(usage) = error.usage {
                event["usage"] = *usage;
            }
            if let Some(degraded) = error.degraded {
                event["degraded"] = *degraded;
            }
            emit(writer, event);
        }
        RuntimeOutcome::GenerateRefused { error, response } => {
            let mut event = json!({
                "event": "error",
                "terminal": true,
                "name": error.talent,
                "error": error.to_string(),
                "reason": response.reason.as_str(),
                "reason_code": response.reason_code.as_ref().map(ReasonCodeValue::as_wire),
                "retryable": response.retryable,
                "blocking": response.blocking,
                "provider": response.provider,
            });
            if let Some(usage) = error.usage {
                event["usage"] = *usage;
            }
            if let Some(degraded) = error.degraded {
                event["degraded"] = *degraded;
            }
            if response.reason_code.as_ref().map(ReasonCodeValue::as_wire)
                == Some("provider_request_rejected")
            {
                event["detail"] = json!(response.detail);
            }
            emit(writer, event);
        }
        RuntimeOutcome::Cancelled => emit(
            writer,
            json!({"event":"error", "terminal":true, "error":"cancelled", "reason_code":"cancelled"}),
        ),
    }
}

#[cfg(feature = "test-hooks")]
pub fn emit_outcome_for_test(writer: &mut impl std::io::Write, outcome: RuntimeOutcome) {
    emit_outcome(writer, outcome);
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_generate::{
        GeneratedResponse, ReasonCode, ReasonCodeValue, RefusalReason, UnknownReasonCode,
    };
    use std::fs;
    use std::io::Cursor;

    #[cfg(feature = "full-tests")]
    #[test]
    fn cancelled_segment_talent_does_not_publish_output_or_retry_failure() {
        use solstone_core_system::work_retry::{self, Unit};
        use std::sync::atomic::{AtomicBool, Ordering};
        for granted in [false, true] {
            for mode in ["positive", "late_generated", "provider_cancelled"] {
                let (_root, paths, context) = fixture(
                    "documents",
                    r#"{
"type":"generate","max_output_tokens":1024,"schedule":"segment","output":"md"
}"#,
                );
                let unit = Unit::Segment {
                    day: "20260101".into(),
                    stream: "desktop".into(),
                    segment: "120000_300".into(),
                    talent: "documents".into(),
                    direct: false,
                };
                let directory = unit.segment_directory(&context.journal).unwrap();
                fs::create_dir_all(directory.join("talents")).unwrap();
                fs::write(
                    directory.join("talents/sense.json"),
                    br#"{"density":"active","content_type":"work"}"#,
                )
                .unwrap();
                let output = directory.join("talents/documents.md");
                let input = work_retry::input::current(&context.journal, &unit).unwrap();
                let mut request = json!({"name":"documents","day":"20260101","segment":"120000_300","stream":"desktop","output_path":output,"_work_unit":unit});
                if granted {
                    work_retry::observe_held(&context.journal, &unit, "analysis_failed", &input)
                        .unwrap();
                    work_retry::request(&context.journal, &unit).unwrap();
                    let permission = work_retry::read(&context.journal, &unit.id().unwrap())
                        .unwrap()
                        .unwrap()
                        .permission(&input, work_retry::DECLARED_FIXES)
                        .unwrap();
                    request["_work_retry"] = serde_json::to_value(permission).unwrap();
                }
                let cancelled = AtomicBool::new(false);
                let executor = |_request: &solstone_core_generate::GenerateRequest| {
                    if mode == "provider_cancelled" {
                        return Ok(GenerateResponse::Cancelled);
                    }
                    if mode == "late_generated" {
                        cancelled.store(true, Ordering::SeqCst);
                    }
                    Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                        id: None,
                        text: "Published text".into(),
                        model: "test-model".into(),
                        finish_reason: "stop".into(),
                        usage: json!({}),
                        thinking: None,
                        schema_validation: None,
                        input_budget: None,
                        request_budget: None,
                        inference: None,
                        hints_applied: vec![],
                    })))
                };
                let check = || cancelled.load(Ordering::SeqCst);
                let outcome = execute_request(
                    request.as_object().unwrap().clone(),
                    &paths,
                    &context,
                    &executor,
                    &mut Vec::new(),
                    &solstone_core_generate::Cancellation::from_fn(&check),
                );
                let record = work_retry::read(&context.journal, &unit.id().unwrap()).unwrap();
                if mode == "positive" {
                    assert!(
                        matches!(outcome, RuntimeOutcome::Finished { .. }),
                        "{outcome:?}"
                    );
                    assert!(output.is_file());
                    if granted {
                        assert_eq!(
                            serde_json::to_value(record.as_ref().unwrap()).unwrap()["failure_count"],
                            0
                        );
                        assert!(record.unwrap().attempt.is_none());
                    } else {
                        // A clean first run has nothing to record.
                        assert!(record.is_none(), "{record:?}");
                    }
                } else {
                    assert!(matches!(outcome, RuntimeOutcome::Cancelled), "{outcome:?}");
                    assert!(!output.exists());
                    assert!(!output.with_file_name("documents.md.sources.json").exists());
                    if granted {
                        let record = record.unwrap();
                        assert_eq!(serde_json::to_value(&record).unwrap()["failure_count"], 0);
                        assert_eq!(record.reason, "analysis_failed");
                        assert!(
                            record.attempt.is_some(),
                            "cancellation must not certify an attempt's terminal outcome"
                        );
                    } else {
                        assert!(record.is_none());
                    }
                }
            }
        }
    }
    fn reason_code_value(code: &str) -> ReasonCodeValue {
        match ReasonCode::new(code) {
            Ok(code) => ReasonCodeValue::Known(code),
            Err(_) => ReasonCodeValue::Unknown(UnknownReasonCode {
                received: code.to_owned(),
                canonical: ReasonCode::new("unknown").expect("unknown is in the generate fixture"),
            }),
        }
    }

    fn fixture(
        name: &str,
        metadata: &str,
    ) -> (tempfile::TempDir, prepare::RuntimePaths, ExecutionContext) {
        let root = tempfile::tempdir().unwrap();
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        fs::create_dir_all(&talent_root).unwrap();
        fs::create_dir_all(&apps_root).unwrap();
        fs::create_dir_all(&templates_dir).unwrap();
        // A one-line frontmatter never parses (the parser needs `{` on its own
        // line), so such a fixture has always run with no metadata. Keep that, and
        // give it the one key every talent must declare.
        let metadata = if metadata.starts_with("{\n") {
            metadata.to_owned()
        } else {
            "{\n\"max_output_tokens\":1024\n}".to_owned()
        };
        fs::write(
            talent_root.join(format!("{name}.md")),
            format!("{metadata}\nworker fixture"),
        )
        .unwrap();
        let paths = prepare::RuntimePaths {
            talent_root,
            apps_root,
            templates_dir,
        };
        let context = ExecutionContext {
            journal: root.path().join("journal"),
        };
        fs::create_dir_all(&context.journal).unwrap();
        fs::create_dir_all(context.journal.join("config")).unwrap();
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"test-model"}}}"#,
        )
        .unwrap();
        (root, paths, context)
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn held_floor_permission_reaches_the_real_model_once() {
        use solstone_core_system::work_retry::{self, Unit};
        let (root, paths, context) = fixture(
            "documents",
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"output\":\"md\"\n}",
        );
        let unit = Unit::Segment {
            day: "20260101".into(),
            stream: "desktop".into(),
            segment: "120000_300".into(),
            talent: "documents".into(),
            direct: false,
        };
        let directory = unit.segment_directory(&context.journal).unwrap();
        fs::create_dir_all(directory.join("talents")).unwrap();
        let sense = directory.join("talents/sense.json");
        let bytes = br#"{"density":"active","content_type":"work"}"#;
        fs::write(&sense, bytes).unwrap();
        let input = work_retry::input::current(&context.journal, &unit).unwrap();
        work_retry::observe_held(&context.journal, &unit, "analysis_failed", &input).unwrap();
        let stub = test_support::one_shot_stub(root.path(), "Recovered text");
        let script = fs::read_to_string(&stub).unwrap().replace(
            "cat >/dev/null",
            "printf x >> \"${0%/*}/calls\"\ncat >/dev/null",
        );
        test_support::install_stub(&stub, &script);
        let client = OneShotClient::at_path(stub);
        let output = directory.join("talents/documents.md");
        let base = json!({"name":"documents", "day":"20260101", "segment":"120000_300", "stream":"desktop", "output_path":output, "_work_unit":unit});
        let run = |request: Value| {
            execute_request(
                request.as_object().unwrap().clone(),
                &paths,
                &context,
                &client,
                &mut Vec::new(),
                &solstone_core_generate::Cancellation::never(),
            )
        };
        assert!(matches!(run(base.clone()), RuntimeOutcome::StageFailed(_)));
        assert!(!root.path().join("calls").exists());
        work_retry::request(&context.journal, &unit).unwrap();
        let grant = work_retry::read(&context.journal, &unit.id().unwrap())
            .unwrap()
            .unwrap()
            .permission(&input, work_retry::DECLARED_FIXES)
            .unwrap();
        let mut request = base.clone();
        request["_work_retry"] = serde_json::to_value(&grant).unwrap();
        let outcome = run(request.clone());
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        assert_eq!(fs::read(root.path().join("calls")).unwrap(), b"x");
        assert!(matches!(run(request), RuntimeOutcome::StageFailed(_)));
        assert_eq!(fs::read(root.path().join("calls")).unwrap(), b"x");
        assert!(
            !work_retry::read(&context.journal, &unit.id().unwrap())
                .unwrap()
                .unwrap()
                .held
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn held_activity_permission_reaches_the_real_writer_once() {
        use solstone_core_system::work_retry::{self, Unit};
        let (root, paths, context) = fixture(
            "participation",
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"output\":\"md\"\n}",
        );
        let unit = Unit::Activity {
            day: "20260101".into(),
            facet: "work".into(),
            activity: "work_120000_300".into(),
            talent: "participation".into(),
        };
        solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
            .unwrap();
        let record = json!({"id":"work_120000_300", "activity":"work", "facet":"work", "segments":["120000_300"]});
        let records = context
            .journal
            .join("facets/work/activities/20260101.jsonl");
        fs::create_dir_all(records.parent().unwrap()).unwrap();
        fs::write(records, format!("{record}\n")).unwrap();
        let input = work_retry::input::current(&context.journal, &unit).unwrap();
        work_retry::observe_held(&context.journal, &unit, "schema_invalid", &input).unwrap();
        let stub = test_support::one_shot_stub(root.path(), "Recovered activity");
        let script = fs::read_to_string(&stub).unwrap().replace(
            "cat >/dev/null",
            "printf x >> \"${0%/*}/calls\"\ncat >/dev/null",
        );
        test_support::install_stub(&stub, &script);
        let client = OneShotClient::at_path(stub);
        let output = context
            .journal
            .join("facets/work/activities/20260101/work_120000_300/participation.md");
        let base = json!({"name":"participation", "day":"20260101", "facet":"work", "activity":record, "output_path":output, "_work_unit":unit});
        let run = |request: Value| {
            execute_request(
                request.as_object().unwrap().clone(),
                &paths,
                &context,
                &client,
                &mut Vec::new(),
                &solstone_core_generate::Cancellation::never(),
            )
        };
        assert!(matches!(run(base.clone()), RuntimeOutcome::StageFailed(_)));
        assert!(!root.path().join("calls").exists());
        work_retry::request(&context.journal, &unit).unwrap();
        let grant = work_retry::read(&context.journal, &unit.id().unwrap())
            .unwrap()
            .unwrap()
            .permission(&input, work_retry::DECLARED_FIXES)
            .unwrap();
        let mut request = base;
        request["_work_retry"] = serde_json::to_value(grant).unwrap();
        let outcome = run(request.clone());
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        assert_eq!(fs::read(root.path().join("calls")).unwrap(), b"x");
        assert_eq!(fs::read_to_string(output).unwrap(), "Recovered activity");
        assert!(matches!(run(request), RuntimeOutcome::StageFailed(_)));
        assert_eq!(fs::read(root.path().join("calls")).unwrap(), b"x");
    }

    fn events(bytes: &[u8]) -> Vec<Value> {
        std::str::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()
            .unwrap()
    }

    fn segment_dir(context: &ExecutionContext, day: &str, segment: &str) -> PathBuf {
        let path = context.journal.join("chronicle").join(day).join(segment);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn source_config(value: Value) -> Map<String, Value> {
        value.as_object().cloned().unwrap()
    }

    #[test]
    fn pulse_generation_uses_current_sources_without_prior_summary_feedback() {
        let (_root, paths, context) =
            fixture("pulse", r#"{"type":"generate","max_output_tokens":1024}"#);
        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone/talent");
        fs::write(
            paths.talent_root.join("pulse.md"),
            fs::read_to_string(payload.join("pulse.md")).unwrap(),
        )
        .unwrap();
        fs::write(
            paths.talent_root.join("pulse.schema.json"),
            fs::read_to_string(payload.join("pulse.schema.json")).unwrap(),
        )
        .unwrap();
        let day = "20260906";
        let segment = "130223_304";
        let activity_dir = context
            .journal
            .join("chronicle")
            .join(day)
            .join("device")
            .join(segment)
            .join("talents");
        fs::create_dir_all(&activity_dir).unwrap();
        fs::write(activity_dir.join("activity.md"), "CURRENT_SOURCE_SENTINEL: deployment checks for a game returned HTTP 404 for a requested file.").unwrap();
        let old_dir = context.journal.join("chronicle/20260905/talents");
        fs::create_dir_all(&old_dir).unwrap();
        let old_path = old_dir.join("pulse.jsonl");
        let old = json!({"title":"STALE_PRIOR_PULSE_SENTINEL", "one_sentence":"An old plan", "full_details":"An old day", "needs_you":[]});
        let old_bytes = format!("{old}\n");
        fs::write(&old_path, &old_bytes).unwrap();
        let home = solstone_core_home::HomeContext::new(&context.journal, jiff::Timestamp::now());
        assert!(
            solstone_core_home::readers::read_latest(&home, day, "pulse", 7)
                .unwrap()
                .to_string()
                .contains("STALE_PRIOR_PULSE_SENTINEL")
        );
        let mut prepared = prepare::prepare(
            source_config(json!({"name":"pulse", "day":day, "prompt":"", "cadence_window":{"since_ms":1788721500742_i64,"segments":[{"day":day,"segment":segment,"stream":"device","ts":1788721683332_i64}],"activities":[]}})),
            &paths, &context, prepare::PrepareMode::Execute,
        ).unwrap();
        let stage = resolve_hook("pulse").unwrap();
        let state = stage.build.unwrap()(
            &mut prepared,
            &context,
            &solstone_core_generate::Cancellation::never(),
        )
        .unwrap();
        stage.prompt_override.unwrap()(&mut prepared, &state).unwrap();
        let text = generate_contents(&prepared)
            .into_iter()
            .filter_map(|part| match part {
                ContentPart::Text { text } => Some(text),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            text.contains("CURRENT_SOURCE_SENTINEL"),
            "current source must reach the model"
        );
        assert!(
            !text.contains("STALE_PRIOR_PULSE_SENTINEL"),
            "generated summaries must not become source evidence"
        );
        let request = generate_request(&prepared).unwrap();
        let mut events = Vec::new();
        emit_generate_input(&mut events, &request, None);
        let event: Value = serde_json::from_slice(&events).unwrap();
        let encoded = solstone_core_generate::encode_one_shot_request(&request).unwrap();
        assert_eq!(
            event["input"],
            serde_json::from_str::<Value>(&encoded).unwrap()
        );
        assert_eq!(event["boundary"], "talent_to_generate");
        assert!(!text.contains("$completed_since"));
        assert!(!text.contains("$as_of"));
        let clock = text
            .split("The current local time is ")
            .nth(1)
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .trim_end_matches('.');
        assert!(solstone_core_time::parse_rfc3339(clock).is_ok());
        assert!(!text.contains("$day_YYYYMMDD"));
        assert!(text.contains(day));
        assert_eq!(
            fs::read_to_string(old_path).unwrap(),
            old_bytes,
            "preparation preserves history"
        );
    }

    #[test]
    fn criterion_5_template_vars_match_python_capitalize_and_keep_unmatched() {
        let mut config = Map::from_iter([
            (
                "user_instruction".to_owned(),
                Value::String("$foo $Foo $missing".to_owned()),
            ),
            (
                "transcript".to_owned(),
                Value::String("${foo} ${Foo}".to_owned()),
            ),
            ("prompt".to_owned(), Value::String("$foo".to_owned())),
        ]);
        apply_template_vars(
            &mut config,
            &Map::from_iter([("foo".to_owned(), Value::String("bAR".to_owned()))]),
        );
        assert_eq!(config["user_instruction"], "bAR Bar $missing");
        assert_eq!(config["transcript"], "bAR Bar");
        assert_eq!(config["prompt"], "bAR");
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn pulse_execution_emits_the_request_received_by_generate_after_start() {
        let (root, paths, context) = fixture(
            "pulse",
            r#"{"type":"generate","max_output_tokens":1024,"hook":{"pre":"pulse","post":"pulse"},"output":"json","accumulate":true}"#,
        );
        let stub = test_support::one_shot_stub(
            root.path(),
            r#"{"title":"T","one_sentence":"S","full_details":"D","needs_you":[]}"#,
        );
        let script = fs::read_to_string(&stub)
            .unwrap()
            .replace("cat >/dev/null", "cat > \"$0.request\"");
        fs::write(&stub, script).unwrap();
        let generate = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            source_config(
                json!({"name":"pulse", "day":"20260907", "prompt":"current request", "cadence_window":{"since_ms":0,"segments":[],"activities":[]}}),
            ),
            &paths,
            &context,
            &generate,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        let emitted = events(&output);
        assert_eq!(emitted[0]["event"], "start");
        let input = emitted
            .iter()
            .find(|event| event["event"] == "generate_input")
            .unwrap();
        let received: Value =
            serde_json::from_slice(&fs::read(stub.with_extension("sh.request")).unwrap()).unwrap();
        assert_eq!(input["input"], received);
        assert_eq!(input["boundary"], "talent_to_generate");
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_23_injected_one_shot_path_reaches_the_client() {
        let root = tempfile::tempdir().unwrap();
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "stubbed"));
        let prepared = PreparedTalent::new(
            "plain".to_owned(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("prompt".to_owned(), Value::String("hello".to_owned())),
            ]),
        );
        let request = generate_request(&prepared).unwrap();
        let GenerateResponse::Generated(response) = client.execute(&request).unwrap() else {
            panic!("stub generates")
        };
        assert_eq!(response.text, "stubbed");
        assert!(
            OneShotClient::at_path(root.path().join("missing"))
                .execute(&request)
                .is_err()
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn sibling_client_uses_the_generate_one_shot_boundary() {
        let root = tempfile::Builder::new()
            .prefix("solstone-talent-generate-client-")
            .tempdir_in("/var/tmp")
            .unwrap();
        let client = configure_generate_client(OneShotClient::at_path(
            test_support::generate_one_shot_stub(root.path(), "generated"),
        ));
        let prepared = PreparedTalent::new(
            "plain".to_owned(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("prompt".to_owned(), Value::String("hello".to_owned())),
            ]),
        );
        let request = generate_request(&prepared).unwrap();
        let GenerateResponse::Generated(response) = client.execute(&request).unwrap() else {
            panic!("stub generates")
        };
        assert_eq!(response.text, "generated");
    }

    #[test]
    fn unsupported_talent_type_is_stage_failed() {
        let (_root, paths, context) = fixture(
            "scoped_cogitate",
            r#"{
"type":"cogitate","max_output_tokens":1024, "load":{"transcripts":false}
}"#,
        );
        let generate =
            OneShotClient::at_path(test_support::one_shot_stub(_root.path(), "generated"));
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"scoped_cogitate", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &generate,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        let RuntimeOutcome::PrepareFailed(prepare::PrepareFailure::Refusal(message)) = outcome
        else {
            panic!("expected PrepareFailed, got {outcome:?}");
        };
        assert_eq!(message, "invalid talent type 'cogitate'");
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_1_ndjson_start_then_finish_writes_derived_output() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "generated"));
        let mut output = Vec::new();
        run_lines(
            Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
            &mut output,
            &paths,
            &context,
            Ok(&client),
        );
        let output_events = events(&output);
        assert_eq!(output_events.len(), 5);
        assert_eq!(output_events[0]["event"], "start");
        assert_eq!(output_events[0]["name"], "plain");
        assert!(output_events[0].get("model").is_some());
        assert!(output_events[0].get("provider").is_some());
        assert_eq!(output_events[1]["event"], "generate_call");
        assert_eq!(output_events[2]["event"], "generate_attempt");
        assert_eq!(output_events[2]["status"], "success");
        assert_eq!(output_events[3]["event"], "index.enqueue");
        assert_eq!(output_events[4]["event"], "finish");
        assert_eq!(
            fs::read_to_string(context.journal.join("chronicle/20260101/talents/plain.md"))
                .unwrap(),
            "generated"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn disabled_talent_skips_and_enabled_talent_runs() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"test-model"}},"talent_overrides":{"talent.system.plain":{"disabled":true}}}"#,
        )
        .unwrap();
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "generated"));
        let request = "{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n";
        let mut disabled_output = Vec::new();
        run_lines(
            Cursor::new(request),
            &mut disabled_output,
            &paths,
            &context,
            Ok(&client),
        );
        let disabled_events = events(&disabled_output);
        assert_eq!(disabled_events.len(), 2);
        assert_eq!(disabled_events[0]["event"], "start");
        assert_eq!(disabled_events[1]["event"], "finish");
        assert_eq!(disabled_events[1]["skip_reason"], "disabled");
        let output_path = context.journal.join("chronicle/20260101/talents/plain.md");
        assert!(!output_path.exists());

        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"test-model"}}}"#,
        )
        .unwrap();
        let mut enabled_output = Vec::new();
        run_lines(
            Cursor::new(request),
            &mut enabled_output,
            &paths,
            &context,
            Ok(&client),
        );
        let enabled_events = events(&enabled_output);
        assert_eq!(enabled_events.len(), 5);
        assert_eq!(enabled_events[0]["event"], "start");
        assert_eq!(enabled_events[1]["event"], "generate_call");
        assert_eq!(enabled_events[2]["event"], "generate_attempt");
        assert_eq!(enabled_events[3]["event"], "index.enqueue");
        assert_eq!(enabled_events[4]["event"], "finish");
        assert_eq!(fs::read_to_string(output_path).unwrap(), "generated");
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_7_schema_validation_blocks_story_commit_end_to_end() {
        let (root, paths, context) = fixture(
            "conversation",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"json", "schema":"story.schema.json", "hook":{"post":"story"}, "load":{"transcripts":false}
}"#,
        );
        fs::write(
            paths.talent_root.join("story.schema.json"),
            r#"{"type":"object","required":["body"]}"#,
        )
        .unwrap();
        let activity_path = context
            .journal
            .join("facets/work/activities/20260101.jsonl");
        fs::create_dir_all(activity_path.parent().unwrap()).unwrap();
        fs::write(
            context.journal.join("facets/work/facet.json"),
            r#"{"title":"Work"}"#,
        )
        .unwrap();
        fs::write(
            &activity_path,
            "{\"id\":\"activity-1\",\"story\":{\"old\":true}}\n",
        )
        .unwrap();
        let before = fs::read(&activity_path).unwrap();
        let client = OneShotClient::at_path(test_support::one_shot_stub_with_schema_validation(
            root.path(),
            r#"{"body":"valid enough for the hook","topics":["work"],"confidence":1,"relations":[]}"#,
            json!({"valid":false,"errors":[{"path":"/body","constraint":"minLength"}]}),
        ));
        let mut output = Vec::new();
        run_lines(
            Cursor::new(
                "{\"name\":\"conversation\",\"day\":\"20260101\",\"facet\":\"work\",\"activity\":{\"id\":\"activity-1\"},\"prompt\":\"hello\"}\n",
            ),
            &mut output,
            &paths,
            &context,
            Ok(&client),
        );
        let output_events = events(&output);
        assert_eq!(output_events.len(), 6);
        assert_eq!(output_events[0]["event"], "start");
        assert_eq!(output_events[1]["event"], "generate_call");
        assert_eq!(output_events[2]["event"], "generate_attempt");
        assert_eq!(output_events[2]["status"], "retry_eligible");
        assert_eq!(output_events[3]["event"], "generate_call");
        assert_eq!(output_events[3]["ordinal"], 1);
        assert_eq!(output_events[4]["event"], "generate_attempt");
        assert_eq!(output_events[4]["status"], "exhausted");
        assert_eq!(output_events[5]["event"], "error");
        assert_eq!(
            output_events[5]["error"],
            "talent output failed schema validation"
        );
        assert_eq!(fs::read(&activity_path).unwrap(), before);
        assert!(
            !context
                .journal
                .join("chronicle/20260101/talents/conversation.json")
                .exists()
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_2_line_loop_skips_blank_reports_one_error_and_continues() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "generated"));
        let input = "\nnot json\n{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n";
        let mut output = Vec::new();
        run_lines(
            Cursor::new(input),
            &mut output,
            &paths,
            &context,
            Ok(&client),
        );
        let output_events = events(&output);
        assert_eq!(
            output_events
                .iter()
                .filter(|event| event["event"] == "error")
                .count(),
            1
        );
        assert_eq!(
            output_events
                .iter()
                .filter(|event| event["event"] == "start")
                .count(),
            1
        );
        assert_eq!(
            output_events
                .iter()
                .filter(|event| event["event"] == "finish")
                .count(),
            1
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_10_unported_hook_and_ported_transcript_loading() {
        let (root, paths, context) = fixture(
            "speaker-attribution-fixture",
            r#"{
"type":"generate","max_output_tokens":1024, "hook":{"pre":"unknown_native_hook"}, "load":{"transcripts":false}
}"#,
        );
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "generated"));
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"speaker-attribution-fixture", "prompt":"$placeholder"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::UnportedHook { ref hook, ref talent } if hook == "unknown_native_hook" && talent == "speaker-attribution-fixture")
        );
        let hook_events = events(&output);
        assert_eq!(hook_events.len(), 1);
        assert_eq!(hook_events[0]["event"], "start");
        assert!(
            !hook_events
                .iter()
                .any(|event| event.get("skip_reason").is_some())
        );
        assert!(
            !hook_events
                .iter()
                .any(|event| event.get("output") == Some(&json!("$placeholder")))
        );

        let (source_root, source_paths, source_context) = fixture(
            "source-fixture",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"transcripts":true,"percepts":false,"talents":{"screen":true}}
}"#,
        );
        let source_client =
            OneShotClient::at_path(test_support::one_shot_stub(source_root.path(), "generated"));
        let source_day = "20260101";
        let source_segment = "090000_60";
        fs::write(
            segment_dir(&source_context, source_day, source_segment).join("capture_audio.jsonl"),
            r#"{"start":"00:00:00","text":"This transcript is long enough to prepare and execute normally."}"#,
        )
        .unwrap();
        let source_request = json!({
            "name":"source-fixture", "day":source_day, "segment":source_segment, "prompt":"hello"
        })
        .as_object()
        .unwrap()
        .clone();
        let source_prepared = prepare::prepare(
            source_request.clone(),
            &source_paths,
            &source_context,
            prepare::PrepareMode::Execute,
        )
        .expect("source fixture prepares");
        assert!(
            source_prepared.config["transcript"]
                .as_str()
                .unwrap()
                .contains("long enough")
        );
        assert_eq!(
            source_prepared.config["source_counts"],
            json!({"transcripts": 1, "percepts": 0, "talents": 0})
        );
        let mut source_output = Vec::new();
        let source_outcome = execute_request(
            source_request,
            &source_paths,
            &source_context,
            &source_client,
            &mut source_output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(matches!(source_outcome, RuntimeOutcome::Finished { .. }));
        emit_outcome(&mut source_output, source_outcome);
        let source_events = events(&source_output);
        assert_eq!(source_events.len(), 4);
        assert_eq!(source_events[0]["event"], "start");
        assert_eq!(source_events[1]["event"], "generate_call");
        assert_eq!(source_events[2]["event"], "generate_attempt");
        assert_eq!(source_events[3]["event"], "finish");
        assert_eq!(source_events[3]["output"], "generated");
    }

    #[test]
    fn criterion_4_execute_request_still_refuses_without_a_brain() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}
}"#,
        );
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"none"}}}"#,
        )
        .unwrap();
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "generated"));
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"plain", "day":"20260101", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        let RuntimeOutcome::PrepareFailed(error) = outcome else {
            panic!("expected PrepareFailed, got {outcome:?}");
        };
        assert_eq!(
            error.to_string(),
            "No model is chosen yet. Choose one in Thinking."
        );
    }

    #[test]
    fn criterion_24_prepare_failures_are_named_outcomes() {
        let (root, paths, _context) = fixture(
            "no-brain-fixture",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}
}"#,
        );
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "generated"));
        fs::write(
            root.path().join("journal/config/journal.json"),
            r#"{"providers":{"active":{"provider":"none"}}}"#,
        )
        .unwrap();
        let mut no_brain = Vec::new();
        let no_brain_outcome = execute_request(
            json!({"name":"no-brain-fixture", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &ExecutionContext {
                journal: root.path().join("journal"),
            },
            &client,
            &mut no_brain,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(matches!(
            no_brain_outcome,
            RuntimeOutcome::PrepareFailed(prepare::PrepareFailure::NoBrainConfigured)
        ));
        emit_outcome(&mut no_brain, no_brain_outcome);
        let no_brain_events = events(&no_brain);
        assert_eq!(
            no_brain_events[0]["error"],
            "No model is chosen yet. Choose one in Thinking."
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_8_framework_failure_is_terminal_and_typed() {
        let (root, paths, context) = fixture(
            "conversation",
            r#"{
"type":"generate","max_output_tokens":1024, "hook":{"post":"story"}, "load":{"transcripts":false}
}"#,
        );
        // Prepare now requires a real named-facet declaration. Poison only the
        // story write path so compose succeeds and commit still fails.
        let work = context.journal.join("facets/work");
        fs::create_dir_all(&work).unwrap();
        fs::write(work.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        fs::write(work.join("activities"), b"not a directory").unwrap();
        let client = OneShotClient::at_path(test_support::one_shot_stub(
            root.path(),
            r#"{"body":"body","topics":["work"],"confidence":1,"relations":[]}"#,
        ));
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({
                "name":"conversation", "day":"20260101", "facet":"work",
                "activity":{"id":"activity-1"}, "prompt":"hello"
            })
            .as_object()
            .unwrap()
            .clone(),
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        let RuntimeOutcome::StageFailed(error) = outcome else {
            panic!("terminal stage failure")
        };
        assert_eq!(error.phase, "commit");
        assert_eq!(error.stage, "story");
        assert_eq!(error.talent, "conversation");
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_1_and_2_and_4_generate_refusal_preserves_structured_facts() {
        let live_detail = "the configured provider could not produce a usable response";
        let cases = [
            (
                "known",
                Some("provider_response_invalid"),
                true,
                false,
                true,
                false,
                "openai",
            ),
            ("absent", None, false, true, false, true, "openai"),
            (
                "unknown",
                Some("future_code"),
                true,
                false,
                false,
                true,
                "openai",
            ),
        ];
        for (label, reason_code, stub_retryable, stub_blocking, retryable, blocking, provider) in
            cases
        {
            let (root, paths, context) = fixture(
                "plain",
                r#"{
"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}
}"#,
            );
            let client = OneShotClient::at_path(test_support::refused_one_shot_stub(
                root.path(),
                reason_code,
                stub_retryable,
                stub_blocking,
                provider,
                live_detail,
            ));
            let mut start = Vec::new();
            let outcome = execute_request(
                json!({"name":"plain", "day":"20260101", "prompt":"hello"})
                    .as_object()
                    .unwrap()
                    .clone(),
                &paths,
                &context,
                &client,
                &mut start,
                &solstone_core_generate::Cancellation::never(),
            );
            let RuntimeOutcome::GenerateRefused { error, response } = &outcome else {
                panic!("{label}: expected GenerateRefused, got {outcome:?}");
            };
            assert_eq!(error.phase, "generate", "{label}");
            assert_eq!(error.stage, "runtime", "{label}");
            assert_eq!(error.talent, "plain", "{label}");
            assert_eq!(
                response.reason.as_str(),
                "provider-response-invalid",
                "{label}"
            );
            assert_eq!(response.provider.as_deref(), Some(provider), "{label}");
            assert_eq!(
                response.reason_code.as_ref().map(ReasonCodeValue::as_wire),
                reason_code,
                "{label}"
            );
            assert_eq!(response.retryable, retryable, "{label}");
            assert_eq!(response.blocking, blocking, "{label}");
            assert!(
                !response
                    .detail
                    .contains("fixture provider-response-invalid"),
                "{label}"
            );
            assert_eq!(&response.detail, live_detail, "{label}");
            assert!(
                !error
                    .to_string()
                    .contains("fixture provider-response-invalid"),
                "{label}"
            );
            let mut emitted = Vec::new();
            emit_outcome(&mut emitted, outcome);
            let output_events = events(&emitted);
            assert_eq!(output_events.len(), 1, "{label}");
            let event = &output_events[0];
            assert_eq!(event["event"], "error", "{label}");
            assert_eq!(event["terminal"], true, "{label}");
            assert_eq!(event["name"], "plain", "{label}");
            let error_text = event["error"].as_str().expect("error string");
            assert!(
                error_text.contains("generate hook 'runtime' for talent 'plain'"),
                "{label}: {error_text}"
            );
            assert!(error_text.contains(live_detail), "{label}: {error_text}");
            assert!(
                !error_text.contains("fixture provider-response-invalid"),
                "{label}"
            );
            assert_eq!(event["reason"], "provider-response-invalid", "{label}");
            match reason_code {
                Some(code) => assert_eq!(event["reason_code"], code, "{label}"),
                None => assert!(event["reason_code"].is_null(), "{label}"),
            }
            assert_eq!(event["retryable"], retryable, "{label}");
            assert_eq!(event["blocking"], blocking, "{label}");
            assert_eq!(event["provider"], provider, "{label}");
        }
    }

    #[test]
    fn criterion_3_required_percepts_are_enabled_and_gathered() {
        let (_root, paths, context) = fixture(
            "required-percepts",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"percepts":"required"}
}"#,
        );
        let day = "20260102";
        let segment = "090000_60";
        fs::write(
            segment_dir(&context, day, segment).join("screen.jsonl"),
            r#"{"timestamp":0,"content":{"window":"Enough recorded percept text to prepare this talent normally."}}"#,
        )
        .unwrap();

        let prepared = prepare::prepare(
            json!({"name":"required-percepts", "day":day, "segment":segment, "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();

        assert!(prepared.config.get("skip_reason").is_none());
        assert!(
            prepared.config["transcript"]
                .as_str()
                .unwrap()
                .contains("Screen Activity")
        );
        assert_eq!(prepared.config["source_counts"]["percepts"], 1);
    }

    #[test]
    fn empty_day_does_not_gather_or_skip() {
        let (_root, paths, context) = fixture(
            "empty-day",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"transcripts":true}
}"#,
        );

        let prepared = prepare::prepare(
            json!({"name":"empty-day", "day":"", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();

        assert!(prepared.config.get("transcript").is_none());
        assert!(prepared.config.get("source_counts").is_none());
        assert!(prepared.config.get("skip_reason").is_none());
    }

    #[test]
    fn criterion_9_gate_does_not_probe_when_no_source_is_enabled() {
        let root = tempfile::tempdir().unwrap();
        let sources =
            source_config(json!({"transcripts": false, "percepts": false, "talents": false}));

        assert!(!check_segment_has_no_input(
            root.path(),
            "20260103",
            "090000_60",
            None,
            &sources,
            Timestamp::now(),
        ));
        assert!(!root.path().join("chronicle").exists());
    }

    #[test]
    fn criterion_9_gate_returns_true_for_content_emptiness() {
        let root = tempfile::tempdir().unwrap();
        let sources = source_config(json!({"transcripts": true}));

        assert!(check_segment_has_no_input(
            root.path(),
            "20260103",
            "090000_60",
            None,
            &sources,
            Timestamp::now(),
        ));
    }

    #[test]
    fn criterion_9_gate_returns_true_for_nonempty_all_empty_data_state() {
        let root = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: root.path().to_path_buf(),
        };
        let path = segment_dir(&context, "20260103", "090000_60");
        fs::write(
            path.join("audio.jsonl"),
            r#"{"_solstone_processing":{"state":"empty"}}"#,
        )
        .unwrap();
        fs::create_dir_all(path.join("talents")).unwrap();
        fs::write(
            path.join("talents/sense.md"),
            "This talent output is deliberately long enough to avoid the content emptiness gate.",
        )
        .unwrap();
        let sources = source_config(json!({"talents": true}));

        assert!(check_segment_has_no_input(
            &context.journal,
            "20260103",
            "090000_60",
            None,
            &sources,
            Timestamp::now(),
        ));
    }

    /// "No input" is saved for good, so it is never said of what can't be read.
    #[cfg(unix)]
    #[test]
    fn a_segment_that_cant_be_read_never_has_no_input() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let day = root.path().join("chronicle/20260103");
        let recording = day.join("desk/090000_60/audio.jsonl");
        fs::create_dir_all(recording.parent().unwrap()).unwrap();
        fs::write(&recording, r#"{"_solstone_processing":{"state":"empty"}}"#).unwrap();
        let sources = source_config(json!({"transcripts": true}));
        let empty = || {
            check_segment_has_no_input(
                root.path(),
                "20260103",
                "090000_60",
                Some("desk"),
                &sources,
                Timestamp::now(),
            )
        };
        assert!(empty());
        // Nor does a run start on it.
        let runs = || {
            [
                json!({"day": "20260103"}),
                json!({"day": "20260103", "segment": "090000_60", "stream": "desk"}),
                json!({"day": "20260103", "span": ["090000_60"], "stream": "desk"}),
            ]
            .map(|mut run| {
                run["sources"] = json!({"transcripts": true});
                transcript::load_transcript(root.path(), run.as_object().unwrap())
                    .map_or_else(|error| error, |_| "ran".to_owned())
            })
        };
        assert_eq!(runs(), ["ran"; 3]);
        for shut in recording.ancestors().take(4) {
            let mode = fs::metadata(shut).unwrap().permissions();
            fs::set_permissions(shut, fs::Permissions::from_mode(0o000)).unwrap();
            assert!(fs::File::open(shut).is_err(), "run without root");
            let (said, runs) = (empty(), runs());
            fs::set_permissions(shut, mode).unwrap();
            assert!(!said, "{shut:?}");
            assert_eq!(runs, ["journal path is not readable"; 3], "{shut:?}");
        }
        assert!(empty());
    }

    #[test]
    fn criterion_12_public_gate_keeps_talent_only_input_when_data_state_is_empty() {
        let root = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: root.path().to_path_buf(),
        };
        let path = segment_dir(&context, "20260103", "090000_60");
        fs::create_dir_all(path.join("talents")).unwrap();
        fs::write(
            path.join("talents/sense.md"),
            "This talent output is deliberately long enough to avoid the content emptiness gate.",
        )
        .unwrap();
        let sources = source_config(json!({"talents": true}));

        assert!(!check_segment_has_no_input(
            &context.journal,
            "20260103",
            "090000_60",
            None,
            &sources,
            Timestamp::now(),
        ));
    }

    #[test]
    fn desktop_activity_check_segment_has_no_input() {
        let root = tempfile::tempdir().unwrap();
        let day = "20260910";
        let segment = "120000_60";
        let stream = "desk";
        let dir = root
            .path()
            .join("chronicle")
            .join(day)
            .join(stream)
            .join(segment);
        fs::create_dir_all(&dir).unwrap();
        let sources = source_config(json!({"percepts": true}));

        let valid_row = r#"{"v":1,"t":"desktop_activity","kind":"foreground","method":"ax","ts":1000,"end_ts":1000,"app":"A"}"#;
        fs::write(
            dir.join("120000_60_desktop_activity.jsonl"),
            format!("{valid_row}\n"),
        )
        .unwrap();

        assert!(!check_segment_has_no_input(
            root.path(),
            day,
            segment,
            Some(stream),
            &sources,
            Timestamp::now(),
        ));

        let unsupported_row = r#"{"v":999,"t":"desktop_activity","kind":"foreground","method":"ax","ts":1000,"end_ts":1000,"app":"A"}"#;
        fs::write(
            dir.join("120000_60_desktop_activity.jsonl"),
            format!("{unsupported_row}\n"),
        )
        .unwrap();

        assert!(check_segment_has_no_input(
            root.path(),
            day,
            segment,
            Some(stream),
            &sources,
            Timestamp::now(),
        ));
    }

    #[test]
    fn criterion_16_talent_filter_reaches_the_talents_count_key() {
        let (_root, paths, context) = fixture(
            "filtered-talents",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"talents":{"app:name":true}}
}"#,
        );
        let day = "20260104";
        let segment = "090000_60";
        let path = segment_dir(&context, day, segment);
        fs::create_dir_all(path.join("talents")).unwrap();
        fs::write(
            path.join("talents/_app_name.md"),
            "This selected talent output is long enough for the gather to retain it.",
        )
        .unwrap();
        fs::write(
            path.join("talents/other.md"),
            "This other talent output must not appear in the gathered transcript.",
        )
        .unwrap();

        let prepared = prepare::prepare(
            json!({"name":"filtered-talents", "day":day, "segment":segment, "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();

        assert_eq!(
            prepared.config["sources"]["talents"],
            json!({"app:name":true})
        );
        assert!(
            prepared.config["transcript"]
                .as_str()
                .unwrap()
                .contains("### _app_name summary")
        );
        assert!(
            !prepared.config["transcript"]
                .as_str()
                .unwrap()
                .contains("other summary")
        );
        assert_eq!(prepared.config["source_counts"]["talents"], 1);
    }

    #[test]
    fn criterion_18_required_source_skip_keeps_gathered_counts() {
        let (_root, paths, context) = fixture(
            "required-missing",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"percepts":"required"}
}"#,
        );
        let day = "20260105";
        let segment = "090000_60";
        segment_dir(&context, day, segment);

        let prepared = prepare::prepare(
            json!({"name":"required-missing", "day":day, "segment":segment, "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();

        assert_eq!(prepared.config["skip_reason"], "missing_required_percepts");
        assert_eq!(
            prepared.config["source_counts"],
            json!({"transcripts":0,"percepts":0,"talents":0})
        );
    }

    #[test]
    fn criterion_18_empty_gather_skips_with_no_input() {
        let (_root, paths, context) = fixture(
            "empty-gather",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"transcripts":true}
}"#,
        );
        let prepared = prepare::prepare(
            json!({"name":"empty-gather", "day":"20260105", "segment":"090000_60", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();

        assert_eq!(prepared.config["skip_reason"], "no_input");
        assert_eq!(
            prepared.config["transcript"],
            "Segment folder not found: 20260105/090000_60"
        );
    }

    #[test]
    fn criterion_18_sparse_gather_prepends_the_exact_input_note() {
        let (_root, paths, context) = fixture(
            "sparse-gather",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"transcripts":true}
}"#,
        );
        let day = "20260105";
        let segment = "090000_60";
        fs::write(
            segment_dir(&context, day, segment).join("capture_audio.jsonl"),
            r#"{"start":"00:00:00","text":"This single transcript entry is long enough to avoid the no input skip."}"#,
        )
        .unwrap();
        let prepared = prepare::prepare(
            json!({"name":"sparse-gather", "day":day, "segment":segment, "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();

        assert_eq!(prepared.config["source_counts"]["transcripts"], 1);
        assert!(prepared.config["transcript"]
            .as_str()
            .unwrap()
            .starts_with("**Input Note:** Limited recordings for this day. Scale analysis to available input.\n\n"));
    }

    #[test]
    fn criterion_18_prepare_skip_emits_start_before_finish() {
        let (root, paths, context) = fixture(
            "ordered-skip",
            r#"{
"type":"generate","max_output_tokens":1024, "load":{"transcripts":true}
}"#,
        );
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "generated"));
        let mut output = Vec::new();
        run_lines(
            Cursor::new(
                "{\"name\":\"ordered-skip\",\"day\":\"20260105\",\"segment\":\"090000_60\",\"prompt\":\"hello\"}\n",
            ),
            &mut output,
            &paths,
            &context,
            Ok(&client),
        );

        let output_events = events(&output);
        assert_eq!(output_events.len(), 2);
        assert_eq!(output_events[0]["event"], "start");
        assert_eq!(
            output_events[1],
            json!({"event":"finish", "name":"ordered-skip", "skip_reason":"no_input"})
        );
    }

    #[test]
    fn share_layout_resolves_and_fails_when_anchor_removed() {
        let root = tempfile::tempdir().unwrap();
        let prefix = root.path().join("tree");
        let bin = prefix.join("bin");
        let share = prefix.join("share");
        fs::create_dir_all(&bin).unwrap();
        for relative in [
            solstone_core_journal::LAYOUT_BUNDLE_ANCHOR,
            solstone_core_journal::LAYOUT_LAYOUT_ANCHOR,
            solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR,
        ] {
            let path = share.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, relative).unwrap();
        }
        let paths = runtime_paths_from_executable_dir(&bin).unwrap();
        assert_eq!(paths.talent_root, share.join("solstone/talent"));
        assert_eq!(paths.apps_root, share.join("solstone/apps"));
        fs::remove_file(share.join(solstone_core_journal::LAYOUT_LAYOUT_ANCHOR)).unwrap();
        assert!(runtime_paths_from_executable_dir(&bin).is_err());
    }

    #[cfg(all(test, unix, feature = "full-tests"))]
    fn stub_invocations(stub: &std::path::Path) -> usize {
        let count_path = stub.parent().unwrap().join(format!(
            "{}.count",
            stub.file_name().unwrap().to_str().unwrap()
        ));
        fs::read_to_string(count_path)
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0)
    }

    // AC1: is_bounded_retry_eligible directly tested on all branches
    #[test]
    fn bounded_retry_eligibility_predicate_table() {
        let generated = |valid: bool| {
            GenerateResponse::Generated(Box::new(GeneratedResponse {
                id: None,
                text: "test".into(),
                model: "test-model".into(),
                finish_reason: "stop".into(),
                usage: json!({}),
                thinking: None,
                schema_validation: Some(if valid {
                    json!({"valid": true, "errors": []})
                } else {
                    json!({"valid": false, "errors": [{"path": "/field", "constraint": "required"}]})
                }),
                input_budget: None,
                request_budget: None,
                inference: None,
                hints_applied: Vec::new(),
            }))
        };
        let refused = |code: Option<&str>| {
            GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::ProviderResponseInvalid,
                reason_code: code.map(reason_code_value),
                retryable: false,
                blocking: false,
                reset_at_ms: None,
                provider: Some("openai".into()),
                detail: "failed".into(),
            })
        };

        // Generated + schema_checked true + failing validation -> true
        assert!(is_bounded_retry_eligible(&generated(false), true));
        // Generated + schema_checked false + failing validation -> false
        assert!(!is_bounded_retry_eligible(&generated(false), false));
        // Generated valid schema -> false regardless of schema_checked
        assert!(!is_bounded_retry_eligible(&generated(true), true));
        assert!(!is_bounded_retry_eligible(&generated(true), false));

        // Refused incomplete_json_length -> true
        assert!(is_bounded_retry_eligible(
            &refused(Some("incomplete_json_length")),
            false
        ));
        assert!(is_bounded_retry_eligible(
            &refused(Some("incomplete_json_length")),
            true
        ));

        // Refused context_budget_exceeded -> false (named negative case)
        assert!(!is_bounded_retry_eligible(
            &refused(Some("context_budget_exceeded")),
            true
        ));
        // Other reason codes / None / unknown -> false
        assert!(!is_bounded_retry_eligible(
            &refused(Some("provider_response_invalid")),
            true
        ));
        assert!(!is_bounded_retry_eligible(&refused(None), true));
        assert!(!is_bounded_retry_eligible(
            &refused(Some("unknown_future_code")),
            true
        ));
    }

    #[cfg(all(test, feature = "full-tests"))]
    // AC2: direct path schema fail then success -> Finished after exactly 2 calls, text from attempt 2
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn generate_and_write_retries_schema_validation_failure_to_success() {
        let (root, paths, context) = fixture(
            "schema_retry",
            r#"{"type":"generate","max_output_tokens":1024, "schema":"test.schema.json", "output":"json", "load":{"transcripts":false}}"#,
        );
        fs::write(
            paths.talent_root.join("test.schema.json"),
            r#"{"type":"object"}"#,
        )
        .unwrap();
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                test_support::generated_response_value(
                    "attempt 1 invalid",
                    json!({"valid": false, "errors": [{"path": "/body", "constraint": "required"}]}),
                ),
                test_support::generated_response_value(
                    r#"{"body":"attempt 2 valid"}"#,
                    json!({"valid": true, "errors": []}),
                ),
            ],
        );
        let client = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"schema_retry", "day":"20260101", "prompt":"hello", "json_schema":{"type":"object"}})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        let RuntimeOutcome::Finished {
            output: finished_output,
            ..
        } = outcome
        else {
            panic!("expected Finished, got {outcome:?}");
        };
        assert_eq!(finished_output, r#"{"body":"attempt 2 valid"}"#);
        assert_eq!(stub_invocations(&stub), 2);
        let attempts: Vec<_> = events(&output)
            .into_iter()
            .filter(|e| e["event"] == "generate_attempt")
            .collect();
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0]["ordinal"], 0);
        assert_eq!(attempts[0]["status"], "retry_eligible");
        assert_eq!(attempts[0]["cause"], "schema_validation_failed");
        assert_eq!(attempts[0]["retry"], true);
        assert_eq!(attempts[0]["terminal"], false);
        assert!(attempts[0].get("prompt").is_none());
        assert!(attempts[0].get("output").is_none());
        assert_eq!(attempts[1]["ordinal"], 1);
        assert_eq!(attempts[1]["status"], "success");
        assert_eq!(attempts[1]["cause"], Value::Null);
        assert_eq!(attempts[1]["retry"], false);
        assert_eq!(attempts[1]["terminal"], false);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // AC3: direct path double schema fail -> SchemaValidationFailed after exactly 2 calls
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn generate_and_write_exhausts_schema_validation_retries() {
        let (root, paths, context) = fixture(
            "schema_exhaust",
            r#"{"type":"generate","max_output_tokens":1024, "schema":"test.schema.json", "output":"json", "load":{"transcripts":false}}"#,
        );
        fs::write(
            paths.talent_root.join("test.schema.json"),
            r#"{"type":"object"}"#,
        )
        .unwrap();
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                test_support::generated_response_value(
                    "attempt 1 invalid",
                    json!({"valid": false, "errors": [{"path": "/body", "constraint": "required"}]}),
                ),
                test_support::generated_response_value(
                    "attempt 2 invalid",
                    json!({"valid": false, "errors": [{"path": "/body", "constraint": "minLength"}]}),
                ),
            ],
        );
        let client = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"schema_exhaust", "day":"20260101", "prompt":"hello", "json_schema":{"type":"object"}})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        let RuntimeOutcome::SchemaValidationFailed { talent, validation } = outcome else {
            panic!("expected SchemaValidationFailed, got {outcome:?}");
        };
        assert_eq!(talent, "schema_exhaust");
        assert_eq!(validation["errors"][0]["constraint"], "minLength");
        assert_eq!(stub_invocations(&stub), 2);
        let attempts: Vec<_> = events(&output)
            .into_iter()
            .filter(|e| e["event"] == "generate_attempt")
            .collect();
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0]["ordinal"], 0);
        assert_eq!(attempts[0]["status"], "retry_eligible");
        assert_eq!(attempts[0]["cause"], "schema_validation_failed");
        assert_eq!(attempts[0]["retry"], true);
        assert_eq!(attempts[0]["terminal"], false);
        assert_eq!(attempts[1]["ordinal"], 1);
        assert_eq!(attempts[1]["status"], "exhausted");
        assert_eq!(attempts[1]["cause"], "schema_validation_failed");
        assert_eq!(attempts[1]["retry"], false);
        assert_eq!(attempts[1]["terminal"], false);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // AC4: incomplete_json_length retry to success and double incomplete_json_length exhaustion
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn generate_and_write_retries_incomplete_json_length_and_exhausts() {
        // Success on attempt 2
        let (root, paths, context) = fixture(
            "json_len_success",
            r#"{"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}}"#,
        );
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                test_support::refused_response_value(
                    Some("incomplete_json_length"),
                    true,
                    false,
                    "test-provider",
                    "incomplete output",
                ),
                test_support::generated_response_value("attempt 2 success", Value::Null),
            ],
        );
        let client = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"json_len_success", "day":"20260101", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        let RuntimeOutcome::Finished {
            output: finished_output,
            ..
        } = outcome
        else {
            panic!("expected Finished, got {outcome:?}");
        };
        assert_eq!(finished_output, "attempt 2 success");
        assert_eq!(stub_invocations(&stub), 2);
        let attempts: Vec<_> = events(&output)
            .into_iter()
            .filter(|e| e["event"] == "generate_attempt")
            .collect();
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0]["ordinal"], 0);
        assert_eq!(attempts[0]["status"], "retry_eligible");
        assert_eq!(attempts[0]["cause"], "incomplete_json_length");
        assert_eq!(attempts[0]["retry"], true);
        assert_eq!(attempts[0]["terminal"], false);
        assert_eq!(attempts[1]["ordinal"], 1);
        assert_eq!(attempts[1]["status"], "success");
        assert_eq!(attempts[1]["cause"], Value::Null);
        assert_eq!(attempts[1]["retry"], false);
        assert_eq!(attempts[1]["terminal"], false);

        // Exhaustion on attempt 2
        let (root2, paths2, context2) = fixture(
            "json_len_exhaust",
            r#"{"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}}"#,
        );
        let stub2 = test_support::sequenced_one_shot_stub(
            root2.path(),
            &[
                test_support::refused_response_value(
                    Some("incomplete_json_length"),
                    true,
                    false,
                    "test-provider",
                    "first refusal",
                ),
                test_support::refused_response_value(
                    Some("incomplete_json_length"),
                    true,
                    false,
                    "test-provider",
                    "second refusal",
                ),
            ],
        );
        let client2 = OneShotClient::at_path(&stub2);
        let mut output2 = Vec::new();
        let outcome2 = execute_request(
            json!({"name":"json_len_exhaust", "day":"20260101", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths2,
            &context2,
            &client2,
            &mut output2,
            &solstone_core_generate::Cancellation::never(),
        );
        let RuntimeOutcome::GenerateRefused { response, .. } = outcome2 else {
            panic!("expected GenerateRefused, got {outcome2:?}");
        };
        assert_eq!(response.detail, "second refusal");
        assert_eq!(stub_invocations(&stub2), 2);
        let attempts2: Vec<_> = events(&output2)
            .into_iter()
            .filter(|e| e["event"] == "generate_attempt")
            .collect();
        assert_eq!(attempts2.len(), 2);
        assert_eq!(attempts2[0]["ordinal"], 0);
        assert_eq!(attempts2[0]["status"], "retry_eligible");
        assert_eq!(attempts2[0]["cause"], "incomplete_json_length");
        assert_eq!(attempts2[0]["retry"], true);
        assert_eq!(attempts2[0]["terminal"], false);
        assert_eq!(attempts2[1]["ordinal"], 1);
        assert_eq!(attempts2[1]["status"], "exhausted");
        assert_eq!(attempts2[1]["cause"], "incomplete_json_length");
        assert_eq!(attempts2[1]["retry"], false);
        assert_eq!(attempts2[1]["terminal"], false);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // AC4a: attempt 1 incomplete_json_length, attempt 2 provider_response_invalid -> terminal carries attempt 2
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn generate_and_write_mixed_failure_preserves_latest_refusal_details() {
        let (root, paths, context) = fixture(
            "mixed_fail",
            r#"{"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}}"#,
        );
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                test_support::refused_response_value(
                    Some("incomplete_json_length"),
                    true,
                    false,
                    "test-provider",
                    "attempt 1 detail",
                ),
                test_support::refused_response_value(
                    Some("provider_response_invalid"),
                    false,
                    true,
                    "test-provider",
                    "attempt 2 detail",
                ),
            ],
        );
        let client = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"mixed_fail", "day":"20260101", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        let RuntimeOutcome::GenerateRefused { response, .. } = outcome else {
            panic!("expected GenerateRefused, got {outcome:?}");
        };
        assert_eq!(
            response.reason_code.as_ref().map(ReasonCodeValue::as_wire),
            Some("provider_response_invalid")
        );
        assert_eq!(response.detail, "attempt 2 detail");
        assert_eq!(stub_invocations(&stub), 2);
        let attempts: Vec<_> = events(&output)
            .into_iter()
            .filter(|e| e["event"] == "generate_attempt")
            .collect();
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0]["ordinal"], 0);
        assert_eq!(attempts[0]["status"], "retry_eligible");
        assert_eq!(attempts[0]["cause"], "incomplete_json_length");
        assert_eq!(attempts[0]["retry"], true);
        assert_eq!(attempts[0]["terminal"], false);
        assert_eq!(attempts[1]["ordinal"], 1);
        assert_eq!(attempts[1]["status"], "exhausted");
        assert_eq!(attempts[1]["cause"], "provider_response_invalid");
        assert_eq!(attempts[1]["retry"], false);
        assert_eq!(attempts[1]["terminal"], false);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // AC4b: first-attempt success executes exactly 1 call
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn generate_and_write_first_attempt_success_invokes_client_once() {
        let (root, paths, context) = fixture(
            "first_success",
            r#"{"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}}"#,
        );
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[test_support::generated_response_value(
                "immediate success",
                Value::Null,
            )],
        );
        let client = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"first_success", "day":"20260101", "prompt":"hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        assert_eq!(stub_invocations(&stub), 1);
        let attempts: Vec<_> = events(&output)
            .into_iter()
            .filter(|e| e["event"] == "generate_attempt")
            .collect();
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0]["ordinal"], 0);
        assert_eq!(attempts[0]["status"], "success");
        assert_eq!(attempts[0]["cause"], Value::Null);
        assert_eq!(attempts[0]["retry"], false);
        assert_eq!(attempts[0]["terminal"], false);
        assert!(attempts[0].get("prompt").is_none());
        assert!(attempts[0].get("output").is_none());
    }

    #[cfg(all(test, feature = "full-tests"))]
    // AC4c: pulse execution with retry emits generate_input exactly once
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn pulse_execution_emits_generate_input_exactly_once_across_retries() {
        let (root, paths, context) = fixture(
            "pulse",
            r#"{"type":"generate","max_output_tokens":1024,"schema":"pulse.schema.json","hook":{"pre":"pulse","post":"pulse"},"output":"json","accumulate":true}"#,
        );
        fs::write(
            paths.talent_root.join("pulse.schema.json"),
            r#"{"type":"object"}"#,
        )
        .unwrap();
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                test_support::generated_response_value(
                    "attempt 1 invalid",
                    json!({"valid": false, "errors": [{"path": "/title", "constraint": "required"}]}),
                ),
                test_support::generated_response_value(
                    r#"{"title":"T","one_sentence":"S","full_details":"D","needs_you":[]}"#,
                    json!({"valid": true, "errors": []}),
                ),
            ],
        );
        let generate = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            source_config(
                json!({"name":"pulse", "day":"20260907", "prompt":"current request", "json_schema":{"type":"object"}, "cadence_window":{"since_ms":0,"segments":[],"activities":[]}}),
            ),
            &paths,
            &context,
            &generate,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        assert_eq!(stub_invocations(&stub), 2);
        let emitted = events(&output);
        let input_events: Vec<_> = emitted
            .iter()
            .filter(|event| event.get("event").and_then(Value::as_str) == Some("generate_input"))
            .collect();
        assert_eq!(
            input_events.len(),
            1,
            "generate_input must be emitted exactly once"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn pulse_schema_exhaustion_returns_schema_validation_failed_without_writing() {
        let (root, paths, context) = fixture(
            "pulse",
            r#"{"type":"generate","schema":"pulse.schema.json","hook":{"pre":"pulse","post":"pulse"},"output":"json","accumulate":true}"#,
        );
        fs::write(
            paths.talent_root.join("pulse.schema.json"),
            r#"{"type":"object"}"#,
        )
        .unwrap();
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                test_support::generated_response_value(
                    "attempt 1 invalid",
                    json!({"valid": false, "errors": [{"path": "/title", "constraint": "required"}]}),
                ),
                test_support::generated_response_value(
                    "attempt 2 invalid",
                    json!({"valid": false, "errors": [{"path": "/title", "constraint": "required"}]}),
                ),
            ],
        );
        let generate = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            source_config(
                json!({"name":"pulse", "day":"20260907", "prompt":"current request", "json_schema":{"type":"object"}, "cadence_window":{"since_ms":0,"segments":[],"activities":[]}}),
            ),
            &paths,
            &context,
            &generate,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(
            matches!(outcome, RuntimeOutcome::SchemaValidationFailed { .. }),
            "{outcome:?}"
        );
        assert_eq!(stub_invocations(&stub), 2);
        assert!(
            !context
                .journal
                .join("chronicle/20260907/talents/pulse.jsonl")
                .exists()
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn pulse_ignores_forged_unavailable_selection_and_input_budget() {
        let run_pulse = |extra: Option<Map<String, Value>>| -> (RuntimeOutcome, Vec<u8>, Value) {
            let (root, paths, context) = fixture(
                "pulse",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schema\":\"pulse.schema.json\",\"hook\":{\"pre\":\"pulse\",\"post\":\"pulse\"},\"output\":\"json\",\"accumulate\":true,\"load\":{\"transcripts\":false,\"percepts\":false,\"talents\":false}\n}",
            );
            fs::write(
                paths.talent_root.join("pulse.schema.json"),
                r#"{"type":"object"}"#,
            )
            .unwrap();
            let stub = test_support::sequenced_one_shot_stub(
                root.path(),
                &[test_support::generated_response_value(
                    r#"{"title":"T","one_sentence":"S","full_details":"D","needs_you":[]}"#,
                    json!({"valid": true, "errors": []}),
                )],
            );
            let generate = OneShotClient::at_path(&stub);
            let segment = context
                .journal
                .join("chronicle/20260907/device_audio/120000_300/talents");
            fs::create_dir_all(&segment).unwrap();
            fs::write(
                segment.join("activity.md"),
                "Rowan proposed a repair; approval remains open.",
            )
            .unwrap();
            let mut req_map = json!({
                "name": "pulse",
                "day": "20260907",
                "prompt": "current request",
                "json_schema": {"type": "object"},
                "cadence_window": {"since_ms": 0, "segments": [{"day":"20260907","stream":"device_audio","segment":"120000_300"}], "activities": []}
            })
            .as_object()
            .unwrap()
            .clone();
            if let Some(extra) = extra {
                req_map.extend(extra);
            }
            fs::create_dir_all(context.journal.join("chronicle/20260907/talents")).unwrap();
            let mut output = Vec::new();
            let outcome = execute_request(
                req_map,
                &paths,
                &context,
                &generate,
                &mut output,
                &solstone_core_generate::Cancellation::never(),
            );
            assert!(
                matches!(outcome, RuntimeOutcome::Finished { .. }),
                "{outcome:?}"
            );
            let jsonl_path = context
                .journal
                .join("chronicle/20260907/talents/pulse.jsonl");
            let line = fs::read_to_string(jsonl_path).unwrap();
            let mut rec: Value = serde_json::from_str(line.lines().next().unwrap()).unwrap();
            if let Some(obj) = rec.as_object_mut() {
                obj.remove("ts");
                obj.remove("generated_at");
            }
            (outcome, output, rec)
        };

        let (base_outcome, _base_out, base_rec) = run_pulse(None);
        assert!(matches!(base_outcome, RuntimeOutcome::Finished { .. }));

        let (a_outcome, a_out, a_rec) = run_pulse(Some(Map::from_iter([
            ("unavailable_selection".into(), json!("zero_slots")),
            ("input_budget".into(), json!({"clipped": true})),
        ])));
        assert!(matches!(a_outcome, RuntimeOutcome::Finished { .. }));
        assert_eq!(
            events(&a_out)
                .iter()
                .filter(|e| e.get("event").and_then(Value::as_str) == Some("unavailable_selection"))
                .count(),
            0
        );
        assert_eq!(a_rec, base_rec);

        let (b_outcome, b_out, b_rec) = run_pulse(Some(Map::from_iter([
            ("unavailable_selection".into(), json!("schema_exhausted")),
            ("input_budget".into(), json!({"clipped": true})),
        ])));
        assert!(matches!(b_outcome, RuntimeOutcome::Finished { .. }));
        assert_eq!(
            events(&b_out)
                .iter()
                .filter(|e| e.get("event").and_then(Value::as_str) == Some("unavailable_selection"))
                .count(),
            0
        );
        assert_eq!(b_rec, base_rec);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn generate_attempt_evidence_records_ordinal_status_cause_and_retry() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "json_schema":{"type":"object"}, "load":{"transcripts":false}
}"#,
        );
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                test_support::generated_response_value(
                    "invalid schema output",
                    json!({"valid": false, "errors": [{"path": "/field", "constraint": "required"}]}),
                ),
                test_support::generated_response_value(
                    r#"{"field":"value"}"#,
                    json!({"valid": true, "errors": []}),
                ),
            ],
        );
        let generate = OneShotClient::at_path(&stub);
        let mut output = Vec::new();
        let outcome = execute_request(
            json!({"name":"plain", "day":"20260101", "prompt":"test"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            &generate,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(matches!(outcome, RuntimeOutcome::Finished { .. }));
        emit_outcome(&mut output, outcome);
        let recorded = events(&output);
        let attempt_events: Vec<_> = recorded
            .iter()
            .filter(|e| e["event"] == "generate_attempt")
            .collect();
        assert_eq!(attempt_events.len(), 2);
        assert_eq!(attempt_events[0]["ordinal"], 0);
        assert_eq!(attempt_events[0]["status"], "retry_eligible");
        assert_eq!(attempt_events[0]["cause"], "schema_validation_failed");
        assert_eq!(attempt_events[0]["retry"], true);
        assert_eq!(attempt_events[0]["terminal"], false);

        assert_eq!(attempt_events[1]["ordinal"], 1);
        assert_eq!(attempt_events[1]["status"], "success");
        assert!(attempt_events[1]["cause"].is_null());
        assert_eq!(attempt_events[1]["retry"], false);
        assert_eq!(attempt_events[1]["terminal"], false);
    }

    #[test]
    fn no_transcript_requests_preserve_instructions_through_local_fitting() {
        use solstone_core_local::{build_messages, fit_contents};
        for field in ["user_instruction", "prompt"] {
            for transcript in [None, Some("")] {
                for instructions in ["EARLY_RULE".to_owned(), "x".repeat(175), "x".repeat(1_024)] {
                    let mut config = source_config(json!({"max_output_tokens":64}));
                    config.insert(field.into(), json!(instructions));
                    if let Some(transcript) = transcript {
                        config.insert("transcript".into(), json!(transcript));
                    }
                    let request =
                        generate_request(&PreparedTalent::new("plain".into(), config)).unwrap();
                    let input =
                        solstone_core_generate_wire::bundled_input(&request, Path::new("unused"))
                            .unwrap();
                    let fitted = fit_contents(
                        &input.contents,
                        input.system_instruction.as_deref(),
                        64,
                        512,
                        &mut |text| u32::try_from(text.len()).unwrap(),
                    );
                    if instructions.len() > 512 {
                        assert!(
                            matches!(fitted, Err(error) if error.reason_code == "context_preserved_overflow")
                        );
                    } else {
                        let (contents, budget) = fitted.unwrap();
                        assert!(budget.is_none(), "no source was dropped");
                        assert_eq!(
                            build_messages(&contents, None),
                            vec![json!({"role":"user", "content":instructions})]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn transcript_fitting_and_explicit_message_separators_keep_their_contract() {
        use solstone_core_local::{build_messages, fit_contents};
        for transcript in ["source".to_owned(), format!("{}NEWEST", "x".repeat(8_000))] {
            let request = generate_request(&PreparedTalent::new("plain".into(), source_config(json!({"max_output_tokens":64,"transcript":transcript,"user_instruction":"EARLY_RULE","prompt":"context"})))).unwrap();
            assert_eq!(
                request.contents,
                vec![
                    ContentPart::Text {
                        text: transcript.clone()
                    },
                    ContentPart::Text {
                        text: "EARLY_RULE".into()
                    },
                    ContentPart::Text {
                        text: "context".into()
                    }
                ]
            );
            let input =
                solstone_core_generate_wire::bundled_input(&request, Path::new("unused")).unwrap();
            let (contents, budget) = fit_contents(&input.contents, None, 64, 1_024, &mut |text| {
                u32::try_from(text.len()).unwrap()
            })
            .unwrap();
            assert_eq!(contents[1], "EARLY_RULE");
            assert_eq!(contents[2], "context");
            if transcript.len() > 1_024 {
                assert!(budget.unwrap().clipped);
                assert!(contents[0].as_str().unwrap().ends_with("NEWEST"));
            } else {
                assert!(budget.is_none());
                assert_eq!(
                    build_messages(&contents, None),
                    vec![json!({"role":"user","content":"source\nEARLY_RULE\ncontext"})]
                );
            }
        }
        let request = generate_request(&PreparedTalent::new("plain".into(), source_config(json!({"max_output_tokens":64,"messages":[{"content":"A"},{"content":""},{"content":"B"}]})))).unwrap();
        let input =
            solstone_core_generate_wire::bundled_input(&request, Path::new("unused")).unwrap();
        assert_eq!(
            build_messages(&input.contents, None),
            vec![json!({"role":"user","content":"A\n\nB"})]
        );
    }

    #[test]
    fn generated_attempt_events_persist_each_returned_input_budget() {
        let clipped =
            json!({"clipped":true,"dropped_chars":321,"dropped_entries":2,"budget_tokens":700});
        let whole =
            json!({"clipped":false,"dropped_chars":0,"dropped_entries":0,"budget_tokens":700});
        for budgets in [
            vec![clipped.clone()],
            vec![whole.clone()],
            vec![Value::Null],
            vec![clipped.clone(), whole.clone()],
        ] {
            let request = retry_test_request("plain");
            let mut output = Vec::new();
            execute_bounded_attempts(
                &request,
                Some(2),
                |ordinal, _| {
                    let mut response = test_support::generated_response_value(
                        "RESULT_ONLY",
                        json!({"valid":ordinal + 1 == budgets.len()}),
                    );
                    response["input_budget"] = budgets[ordinal].clone();
                    Ok(
                        solstone_core_generate::decode_one_shot_response(&response.to_string())
                            .unwrap(),
                    )
                },
                |event| emit(&mut output, event),
            )
            .unwrap();
            let recorded = events(&output);
            let attempts = recorded
                .iter()
                .filter(|event| event["event"] == "generate_attempt")
                .collect::<Vec<_>>();
            assert_eq!(attempts.len(), budgets.len());
            assert_eq!(
                recorded
                    .iter()
                    .filter(|event| event["event"] == "generate_call")
                    .count(),
                budgets.len()
            );
            for (ordinal, event) in attempts.iter().enumerate() {
                assert_eq!(event["input_budget"], budgets[ordinal]);
                assert_eq!(event["ordinal"], ordinal);
                assert_eq!(event["batch"], 2);
            }
            let output = String::from_utf8(output).unwrap();
            assert!(!output.contains("RESULT_ONLY"));
            assert!(!output.contains("document activity"));
        }
    }

    fn retry_test_request(name: &str) -> GenerateRequest {
        generate_request(&PreparedTalent::new(name.into(), json!({"max_output_tokens":9216,"prompt":"document activity","json_schema":{"type":"object"}})
                .as_object().unwrap().clone())).unwrap()
    }

    #[test]
    fn mobile_allowance_reaches_each_tracked_retry_without_changing_the_base_request() {
        use solstone_core_generate::{ClientError, GenerateExecutor};
        use std::sync::Mutex;
        use std::time::Duration;

        #[derive(Default)]
        struct Capture(Mutex<Vec<(Option<f64>, Duration)>>);
        impl GenerateExecutor for Capture {
            fn execute(&self, _: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                panic!("the talent allowance was lost");
            }
            fn execute_with_mobile_local_timeout(
                &self,
                request: &GenerateRequest,
                timeout: Duration,
            ) -> Result<GenerateResponse, ClientError> {
                let mut calls = self.0.lock().unwrap();
                calls.push((request.timeout_s, timeout));
                let response =
                    test_support::generated_response_value("{}", json!({"valid":calls.len() == 2}));
                Ok(
                    solstone_core_generate::decode_one_shot_response(&response.to_string())
                        .unwrap(),
                )
            }
        }
        let mut request = retry_test_request("screen");
        request.timeout_s = Some(480.0);
        let capture = Capture::default();
        let adapted = MobileLocalTimeoutExecutor {
            inner: &capture,
            timeout: Some(Duration::from_secs(1200)),
        };
        let tracked = usage::TrackingExecutor::new(&adapted);
        execute_bounded_attempts(
            &request,
            Some(2),
            |_, request| {
                tracked.execute(request).map_err(|error| {
                    StageError::new("generate", "test", "declared", error.to_string())
                })
            },
            |_| {},
        )
        .unwrap();
        assert_eq!(
            *capture.0.lock().unwrap(),
            vec![(Some(480.0), Duration::from_secs(1200)); 2]
        );
        assert_eq!(tracked.usage().unwrap()["attempts"], 2);

        let direct = |received: &GenerateRequest| {
            assert_eq!(received, &request);
            Ok(GenerateResponse::Cancelled)
        };
        assert_eq!(
            direct
                .execute_with_mobile_local_timeout(&request, Duration::from_secs(1200))
                .unwrap(),
            GenerateResponse::Cancelled
        );
    }

    #[test]
    fn a_talent_logs_the_request_it_sent_only_when_logging_is_on() {
        use solstone_core_generate::{ClientError, GenerateExecutor};
        use std::sync::Mutex;
        #[derive(Default)]
        struct Capture(Mutex<Vec<GenerateRequest>>);
        impl GenerateExecutor for Capture {
            fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                self.0.lock().unwrap().push(request.clone());
                Ok(solstone_core_generate::decode_one_shot_response(
                    &test_support::generated_response_value("{}", json!({"valid":true}))
                        .to_string(),
                )
                .unwrap())
            }
        }
        for enabled in [false, true] {
            let mut prepared = PreparedTalent::new(
                "declared".into(),
                json!({"max_output_tokens":512,"prompt":"literal source"})
                    .as_object()
                    .unwrap()
                    .clone(),
            );
            prepared.log_generate_input = enabled;
            let capture = Capture::default();
            let mut output = Vec::new();
            generate_response(&mut prepared, &capture, &mut output).unwrap();
            let logged: Vec<_> = events(&output)
                .into_iter()
                .filter(|event| event["event"] == "generate_input")
                .collect();
            if !enabled {
                assert!(logged.is_empty(), "{logged:?}");
                continue;
            }
            let sent = capture.0.lock().unwrap();
            assert_eq!(sent.len(), 1);
            assert_eq!(logged.len(), 1);
            let replayed =
                solstone_core_generate::decode_one_shot_request(&logged[0]["input"].to_string())
                    .unwrap();
            assert_eq!(replayed, sent[0], "the log replays the exact request");
        }
    }

    #[test]
    fn runtime_only_forwards_the_talent_allowance_on_mobile() {
        use solstone_core_generate::{ClientError, GenerateExecutor};
        use std::sync::Mutex;
        #[derive(Default)]
        struct Capture(Mutex<Vec<bool>>);
        impl GenerateExecutor for Capture {
            fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                self.0.lock().unwrap().push(false);
                assert_eq!(request.timeout_s, Some(480.0));
                Ok(solstone_core_generate::decode_one_shot_response(
                    &test_support::generated_response_value("{}", json!({"valid":true}))
                        .to_string(),
                )
                .unwrap())
            }
            fn execute_with_mobile_local_timeout(
                &self,
                request: &GenerateRequest,
                timeout: std::time::Duration,
            ) -> Result<GenerateResponse, ClientError> {
                self.0.lock().unwrap().push(true);
                assert_eq!(request.timeout_s, Some(480.0));
                assert_eq!(timeout, std::time::Duration::from_secs(1200));
                Ok(solstone_core_generate::decode_one_shot_response(
                    &test_support::generated_response_value("{}", json!({"valid":true}))
                        .to_string(),
                )
                .unwrap())
            }
        }
        let mut prepared = PreparedTalent::new("declared".into(), json!({
            "max_output_tokens":512,"timeout_s":480,"mobile_local_timeout_s":1200,"prompt":"literal source"
        }).as_object().unwrap().clone());
        let capture = Capture::default();
        generate_response(&mut prepared, &capture, &mut Vec::new()).unwrap();
        assert_eq!(
            *capture.0.lock().unwrap(),
            vec![cfg!(any(target_os = "android", target_os = "ios"))]
        );
    }

    #[test]
    fn a_compact_screen_retry_logs_the_request_it_sends_when_logging_is_on() {
        for log_input in [false, true] {
            let request = retry_test_request("screen");
            let mut calls = Vec::new();
            let mut events = Vec::new();
            execute_logged_attempts(
                &request,
                Some(2),
                log_input,
                |ordinal, attempt| {
                    calls.push(attempt.clone());
                    let response = if ordinal == 0 {
                        test_support::refused_response_value(
                            Some("incomplete_json_length"),
                            true,
                            false,
                            "test",
                            "refused",
                        )
                    } else {
                        test_support::generated_response_value("{}", json!({"valid":true}))
                    };
                    Ok(
                        solstone_core_generate::decode_one_shot_response(&response.to_string())
                            .unwrap(),
                    )
                },
                |event| events.push(event),
            )
            .unwrap();
            assert_eq!(calls.len(), 2);
            assert_ne!(calls[1], request, "the retry is compacted");
            let logged: Vec<_> = events
                .iter()
                .filter(|event| event["event"] == "generate_input")
                .collect();
            if !log_input {
                assert!(logged.is_empty(), "{logged:?}");
                continue;
            }
            assert_eq!(logged.len(), 1);
            assert_eq!(
                (&logged[0]["ordinal"], &logged[0]["batch"]),
                (&json!(1), &json!(2))
            );
            let replayed =
                solstone_core_generate::decode_one_shot_request(&logged[0]["input"].to_string())
                    .unwrap();
            assert_eq!(replayed, calls[1]);
        }
    }

    #[test]
    fn compact_length_retry_applies_to_screen_and_json_talents_and_stays_bounded() {
        for name in ["screen", "activity", "activity_media"] {
            for cause in [
                "incomplete_json_length",
                "schema_validation_failed",
                "provider_quota_exceeded",
                "success",
            ] {
                let mut request = retry_test_request(name);
                request.system_instruction = Some("Existing instruction.".into());
                let mut calls = Vec::new();
                let mut events = Vec::new();
                let outcome = execute_bounded_attempts(
                    &request,
                    Some(2),
                    |_, attempt| {
                        calls.push(attempt.clone());
                        let response = match cause {
                            "success" => {
                                test_support::generated_response_value("{}", json!({"valid":true}))
                            }
                            "schema_validation_failed" => {
                                test_support::generated_response_value("{}", json!({"valid":false}))
                            }
                            _ => test_support::refused_response_value(
                                Some(cause),
                                true,
                                cause == "provider_quota_exceeded",
                                "test",
                                "refused",
                            ),
                        };
                        Ok(
                            solstone_core_generate::decode_one_shot_response(&response.to_string())
                                .unwrap(),
                        )
                    },
                    |event| events.push(event),
                )
                .unwrap();
                assert_eq!(calls[0], request);
                let retry = matches!(cause, "incomplete_json_length" | "schema_validation_failed");
                assert_eq!(calls.len(), if retry { 2 } else { 1 });
                if retry {
                    let mut second = calls[1].clone();
                    if cause == "incomplete_json_length" {
                        let sys = second.system_instruction.as_deref().unwrap();
                        assert_ne!(second.system_instruction, request.system_instruction);
                        assert!(sys.starts_with("Existing instruction."));
                        if name == "screen" {
                            assert!(sys.contains("narrative"));
                            assert!(sys.contains("compact single-line JSON"));
                        } else {
                            assert!(sys.contains(COMPACT_JSON_RETRY_DIRECTIVE));
                            assert!(!sys.contains("narrative"));
                        }
                        second.system_instruction = request.system_instruction.clone();
                    }
                    assert_eq!(second, request);
                }
                assert_eq!(
                    events.last().unwrap()["status"],
                    if cause == "success" {
                        "success"
                    } else {
                        "exhausted"
                    }
                );
                assert_eq!(events.last().unwrap()["retry"], false);
                assert_eq!(events.last().unwrap()["batch"], 2);
                assert_eq!(
                    matches!(outcome, GenerateResponse::Refused(_)),
                    !matches!(cause, "success" | "schema_validation_failed")
                );
            }
        }
    }

    #[test]
    fn compact_json_retry_handles_attempt0_directive_none_system_idempotency_and_log_input() {
        // 1. activity_media attempt 0 already ends with COMPACT_JSON_OUTPUT_DIRECTIVE:
        //    retry MUST still append COMPACT_JSON_RETRY_DIRECTIVE (no substring collision).
        let mut am_req = retry_test_request("activity_media");
        let base_wire = activity_media::wire_system_instruction("Existing matching rules.");
        am_req.system_instruction = Some(base_wire.clone());
        let mut calls = Vec::new();
        let mut events = Vec::new();
        execute_logged_attempts(
            &am_req,
            Some(1),
            true,
            |ordinal, attempt| {
                calls.push(attempt.clone());
                let response = if ordinal == 0 {
                    test_support::refused_response_value(
                        Some("incomplete_json_length"),
                        true,
                        false,
                        "test",
                        "refused",
                    )
                } else {
                    test_support::generated_response_value("{}", json!({"valid":true}))
                };
                Ok(
                    solstone_core_generate::decode_one_shot_response(&response.to_string())
                        .unwrap(),
                )
            },
            |event| events.push(event),
        )
        .unwrap();
        assert_eq!(calls.len(), 2);
        let retry_sys = calls[1].system_instruction.as_deref().unwrap();
        assert!(retry_sys.starts_with(&base_wire));
        assert!(retry_sys.contains(COMPACT_JSON_RETRY_DIRECTIVE));
        assert!(!retry_sys.contains("narrative"));
        // Second application is strictly idempotent.
        assert_eq!(compact_json_retry(&calls[1]), calls[1]);
        // log_input == true emits generate_input at ordinal 1 matching the compacted retry.
        let logged: Vec<_> = events
            .iter()
            .filter(|e| e["event"] == "generate_input")
            .collect();
        assert_eq!(logged.len(), 1);
        assert_eq!(
            (&logged[0]["ordinal"], &logged[0]["batch"]),
            (&json!(1), &json!(1))
        );
        let replayed =
            solstone_core_generate::decode_one_shot_request(&logged[0]["input"].to_string())
                .unwrap();
        assert_eq!(replayed, calls[1]);

        // 2. Non-framed JSON talent (e.g. sense) starting with system_instruction: None
        //    gets COMPACT_JSON_RETRY_DIRECTIVE cleanly with no leading blank separator,
        //    and log_input == false emits zero generate_input events.
        let mut sense_req = retry_test_request("sense");
        sense_req.system_instruction = None;
        let mut sense_calls = Vec::new();
        let mut sense_events = Vec::new();
        execute_logged_attempts(
            &sense_req,
            None,
            false,
            |ordinal, attempt| {
                sense_calls.push(attempt.clone());
                let response = if ordinal == 0 {
                    test_support::refused_response_value(
                        Some("incomplete_json_length"),
                        true,
                        false,
                        "test",
                        "refused",
                    )
                } else {
                    test_support::generated_response_value("{}", json!({"valid":true}))
                };
                Ok(
                    solstone_core_generate::decode_one_shot_response(&response.to_string())
                        .unwrap(),
                )
            },
            |event| sense_events.push(event),
        )
        .unwrap();
        assert_eq!(sense_calls.len(), 2);
        assert_eq!(
            sense_calls[1].system_instruction.as_deref(),
            Some(COMPACT_JSON_RETRY_DIRECTIVE)
        );
        assert!(sense_events.iter().all(|e| e["event"] != "generate_input"));

        // 3. Negative twins: schema_validation_failed and non-JSON incomplete_json_length
        //    must leave the request unmodified and emit zero extra generate_input events
        //    even when log_input == true.
        for (is_non_json, cause) in [
            (false, "schema_validation_failed"),
            (true, "incomplete_json_length"),
        ] {
            let mut req = retry_test_request("sense");
            req.system_instruction = Some("Keep untouched.".into());
            if is_non_json {
                req.json_output = false;
                req.json_schema = None;
            }
            let mut c = Vec::new();
            let mut ev = Vec::new();
            execute_logged_attempts(
                &req,
                Some(3),
                true,
                |ordinal, attempt| {
                    c.push(attempt.clone());
                    let response = if ordinal == 0 && cause == "schema_validation_failed" {
                        test_support::generated_response_value("{}", json!({"valid":false}))
                    } else if ordinal == 0 {
                        test_support::refused_response_value(
                            Some(cause),
                            true,
                            false,
                            "test",
                            "refused",
                        )
                    } else {
                        test_support::generated_response_value("{}", json!({"valid":true}))
                    };
                    Ok(
                        solstone_core_generate::decode_one_shot_response(&response.to_string())
                            .unwrap(),
                    )
                },
                |event| ev.push(event),
            )
            .unwrap();
            assert_eq!(c.len(), 2);
            assert_eq!(c[1], req, "is_non_json={is_non_json} cause={cause}");
            assert!(
                ev.iter().all(|e| e["event"] != "generate_input"),
                "no generate_input expected when request unchanged (is_non_json={is_non_json} cause={cause})"
            );
        }
    }

    #[test]
    fn generate_request_preserves_and_validates_the_talent_timeout() {
        let mut prepared = PreparedTalent::new(
            "sense".into(),
            json!({"max_output_tokens":6912,"prompt":"Assess the segment."})
                .as_object()
                .unwrap()
                .clone(),
        );
        assert_eq!(generate_request(&prepared).unwrap().timeout_s, None);
        for value in [json!(480), json!(480.5), json!(0), json!(-1)] {
            prepared.config.insert("timeout_s".into(), value.clone());
            let request = generate_request(&prepared).unwrap();
            assert_eq!(request.timeout_s, value.as_f64());
            let wire = solstone_core_generate::encode_one_shot_request(&request).unwrap();
            assert_eq!(
                solstone_core_generate::decode_one_shot_request(&wire)
                    .unwrap()
                    .timeout_s,
                value.as_f64()
            );
        }
        prepared.config.insert("timeout_s".into(), Value::Null);
        assert_eq!(generate_request(&prepared).unwrap().timeout_s, None);
        for value in [json!("480"), json!(true), json!([]), json!({}), json!(1e30)] {
            prepared.config.insert("timeout_s".into(), value);
            assert!(generate_request(&prepared).is_err());
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn screen_length_retry_changes_only_instruction() {
        let root = tempfile::tempdir().unwrap();
        let mut prepared = PreparedTalent::new(
            "screen".into(),
            json!({
                "max_output_tokens":9216,
                "prompt":"Document the screen activity.",
                "transcript":"10:00 opened src/main.rs; 10:01 fixed E0425; 10:02 tests passed.",
                "json_schema":{"type":"object"}
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let stub = test_support::sequenced_one_shot_stub(
            root.path(),
            &[
                test_support::refused_response_value(
                    Some("incomplete_json_length"),
                    true,
                    false,
                    "test-provider",
                    "incomplete output",
                ),
                test_support::generated_response_value(
                    r#"{"narrative":"You fixed E0425; tests passed.","entities":[]}"#,
                    json!({"valid":true}),
                ),
            ],
        );
        let mut output = Vec::new();
        let response =
            generate_response(&mut prepared, &OneShotClient::at_path(&stub), &mut output).unwrap();
        assert!(response.0.contains("tests passed"));
        let read_request = |ordinal| {
            solstone_core_generate::decode_one_shot_request(
                &fs::read_to_string(format!("{}.request_{ordinal}", stub.display())).unwrap(),
            )
            .unwrap()
        };
        let first = read_request(1);
        let second = read_request(2);
        assert_eq!(first, generate_request(&prepared).unwrap());
        assert_ne!(second.system_instruction, first.system_instruction);
        let mut restored = second;
        restored.system_instruction = first.system_instruction.clone();
        assert_eq!(
            restored, first,
            "retry must retain source, schema and output ceiling"
        );
        assert_eq!(stub_invocations(&stub), 2);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn exhausted_compact_screen_retry_preserves_the_published_output() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("screen.json");
        let previous = br#"{"narrative":"Earlier complete output","entities":[]}"#;
        fs::write(&path, previous).unwrap();
        let mut prepared = PreparedTalent::new(
            "screen".into(),
            json!({"max_output_tokens":9216,"prompt":"screen activity",
                "json_schema":{"type":"object"},"output":"json","output_path":path})
            .as_object()
            .unwrap()
            .clone(),
        );
        let refused = test_support::refused_response_value(
            Some("incomplete_json_length"),
            true,
            false,
            "test",
            "incomplete",
        );
        let stub = test_support::sequenced_one_shot_stub(root.path(), &[refused.clone(), refused]);
        let mut events = Vec::new();
        let outcome = generate_and_write(
            &mut prepared,
            &ExecutionContext {
                journal: root.path().join("journal"),
            },
            &OneShotClient::at_path(&stub),
            &mut events,
            None,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(matches!(outcome, RuntimeOutcome::GenerateRefused { .. }));
        assert_eq!(stub_invocations(&stub), 2);
        assert_eq!(fs::read(path).unwrap(), previous);
        assert!(!root.path().join("journal/chronicle").exists());
    }

    #[test]
    fn bounded_attempts_record_client_failure_at_either_ordinal() {
        for (fail_at, batch) in [(0, None), (1, Some(3))] {
            let mut calls = 0;
            let mut recorded = Vec::new();
            let outcome = execute_bounded_attempts(
                &retry_test_request("plain"),
                batch,
                |ordinal, _request| {
                    calls += 1;
                    if ordinal == fail_at {
                        Err(StageError::new(
                            "generate",
                            "runtime",
                            "plain",
                            "broken protocol",
                        ))
                    } else {
                        solstone_core_generate::decode_one_shot_response(
                            &test_support::generated_response_value("bad", json!({"valid":false}))
                                .to_string(),
                        )
                        .map_err(|error| StageError::new("generate", "runtime", "plain", error))
                    }
                },
                |event| recorded.push(event),
            );
            assert_eq!(calls, fail_at + 1);
            // Each call is on record before the client is asked, then its attempt.
            assert_eq!(recorded.len(), 2 * (fail_at + 1));
            for (ordinal, pair) in recorded.chunks(2).enumerate() {
                let (call, attempt) = (&pair[0], &pair[1]);
                assert_eq!(call["event"], "generate_call");
                assert_eq!(call["ordinal"], ordinal);
                assert_eq!(call["batch"], json!(batch));
                assert_eq!(attempt["event"], "generate_attempt");
                assert_eq!(attempt["ordinal"], ordinal);
                assert_eq!(attempt["batch"], json!(batch));
                assert_eq!(attempt["terminal"], false);
                assert_eq!(attempt["retry"], ordinal < fail_at);
            }
            let failed = recorded.last().unwrap();
            assert_eq!(failed["status"], "error");
            assert_eq!(failed["cause"], "talent_stage_failed");
            let RuntimeOutcome::StageFailed(error) = outcome.unwrap_err() else {
                panic!("client failure lost")
            };
            assert_eq!(error.detail, "broken protocol");
        }
    }

    #[test]
    fn uncoded_refusal_is_failed_without_retry() {
        let mut calls = 0;
        let mut recorded = Vec::new();
        let response = execute_bounded_attempts(
            &retry_test_request("plain"),
            None,
            |_, _request| {
                calls += 1;
                Ok(GenerateResponse::Refused(RefusedResponse {
                    id: None,
                    reason: RefusalReason::ProviderResponseInvalid,
                    reason_code: None,
                    retryable: true,
                    blocking: false,
                    reset_at_ms: None,
                    provider: None,
                    detail: "uncoded refusal".into(),
                }))
            },
            |event| recorded.push(event),
        )
        .unwrap();
        assert!(matches!(response, GenerateResponse::Refused(_)));
        assert_eq!(calls, 1);
        assert_eq!(recorded.len(), 2);
        assert_eq!(recorded[0]["event"], "generate_call");
        assert_eq!(recorded[1]["status"], "exhausted");
        assert!(recorded[1]["cause"].is_null());
        assert_eq!(recorded[1]["retry"], false);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn briefing_saves_model_attention_without_reading_historical_tracking_lists() {
        let (root, paths, context) = fixture(
            "morning_briefing",
            r#"{
"type":"generate","max_output_tokens":1024,"schedule":"daily","output":"json","hook":{"pre":"morning_briefing"}
}"#,
        );
        for (id, name, principal) in [("owner", "Jordan", true), ("pat", "Pat", false)] {
            let dir = context.journal.join("entities").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("entity.json"),
                json!({"id":id,"name":name,"type":"Person","is_principal":principal}).to_string(),
            )
            .unwrap();
        }
        let facet = context.journal.join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(
            facet.join("facet.json"),
            json!({"title":"Work"}).to_string(),
        )
        .unwrap();
        let historical_path = facet.join("activities/20251201.jsonl");
        let historical = json!({"id":"old","created_at":1764547200000_i64,"commitments":[{"owner":"you","owner_entity_id":"owner","action":"send report"},{"owner":"Pat","owner_entity_id":"pat","counterparty_entity_id":"owner","action":"send estimate"}]}).to_string();
        fs::write(&historical_path, &historical).unwrap();
        let attention = json!([
            {"text":"Prepare for today's meeting","source_id":"sol://calendar/meeting"},
            {"text":"Yesterday's audio is still processing","source_id":"sol://chronicle/20251231/audio"}
        ]);
        fs::create_dir_all(context.journal.join("config")).unwrap();
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"prepared-model"}}}"#,
        )
        .unwrap();
        let briefing = |model: &str| json!({"metadata":{"model":model},"yesterday":[],"needs_attention":attention,"reading":[]});
        let model_output = briefing("solstone").to_string();
        let client =
            OneShotClient::at_path(test_support::one_shot_stub(root.path(), &model_output));
        let output_path = context.journal.join("briefing.json");
        let mut events = Vec::new();
        let request = json!({"name":"morning_briefing","day":"20260101","output_path":output_path})
            .as_object()
            .unwrap()
            .clone();
        let RuntimeOutcome::Finished { output, .. } = execute_request(
            request,
            &paths,
            &context,
            &client,
            &mut events,
            &solstone_core_generate::Cancellation::never(),
        ) else {
            panic!("briefing did not finish")
        };
        let result: Value = serde_json::from_str(&output).unwrap();
        assert_eq!(result["metadata"]["model"], json!("prepared-model"));
        assert!(
            result["metadata"]["generated"]
                .as_str()
                .is_some_and(|stamp| !stamp.is_empty()),
            "expected stamped metadata.generated in {result}"
        );
        assert_eq!(result["yesterday"], json!([]));
        assert_eq!(result["needs_attention"], attention);
        assert_eq!(result["reading"], json!([]));
        assert_eq!(fs::read_to_string(output_path).unwrap(), output);
        assert_eq!(fs::read(&historical_path).unwrap(), historical.as_bytes());
    }

    #[test]
    fn test_lock_token_mismatch_fences_write() {
        let (root, paths, context) = fixture(
            "morning_briefing",
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024, \"schedule\":\"daily\", \"output\":\"md\"\n}",
        );
        let day = "20260101";
        let out_path = context.journal.join("briefing.md");
        let identity =
            solstone_core_journal_io::DailyUnitIdentity::new(day, "morning_briefing", None);
        let mut record =
            solstone_core_journal_io::DailyUnitRecord::new(identity.clone(), "rev-1", "contract-1");
        record.lock_token = Some("newer-token".to_owned());
        solstone_core_journal_io::save_daily_unit_record(&context.journal, &record).unwrap();

        let client =
            OneShotClient::at_path(test_support::one_shot_stub(root.path(), "briefing content"));
        let mut output = Vec::new();
        let request = json!({
            "name": "morning_briefing",
            "day": day,
            "lock_token": "stale-worker-token",
            "output_path": out_path.display().to_string(),
        })
        .as_object()
        .unwrap()
        .clone();

        let outcome = execute_request(
            request,
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(matches!(outcome, RuntimeOutcome::StageFailed(_)));
        assert!(!out_path.exists());
    }

    #[test]
    fn test_missing_record_with_lock_token_fails_closed() {
        let (root, paths, context) = fixture(
            "morning_briefing",
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024, \"schedule\":\"daily\", \"output\":\"md\"\n}",
        );
        let day = "20260101";
        let out_path = context.journal.join("briefing.md");

        let client =
            OneShotClient::at_path(test_support::one_shot_stub(root.path(), "briefing content"));
        let mut output = Vec::new();
        let request = json!({
            "name": "morning_briefing",
            "day": day,
            "lock_token": "orphan-token",
            "output_path": out_path.display().to_string(),
        })
        .as_object()
        .unwrap()
        .clone();

        let outcome = execute_request(
            request,
            &paths,
            &context,
            &client,
            &mut output,
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(matches!(outcome, RuntimeOutcome::StageFailed(_)));
        assert!(!out_path.exists());
    }

    #[test]
    fn stage_failed_json_includes_structured_review_identity_fields() {
        let identity = solstone_core_journal_io::DailyUnitIdentity::new(
            "20260910",
            "entities:entities_review",
            Some("work".into()),
        );
        let error = StageError::owner_conflict(
            &identity,
            "daily_publication",
            solstone_core_entity::ReviewOwnerConflictKind::AliasClaimed,
            "conflict: promotion alias was claimed after preparation",
        );
        let mut output = Vec::new();
        emit_outcome(&mut output, RuntimeOutcome::StageFailed(error));
        let events = events(&output);
        assert_eq!(events.len(), 1);
        assert_eq!(
            events[0],
            json!({
                "event": "error",
                "terminal": true,
                "name": "entities:entities_review",
                "error": "conflict hook 'daily_publication' for talent 'entities:entities_review': conflict: promotion alias was claimed after preparation",
                "reason_code": "daily_owner_conflict",
                "day": "20260910",
                "facet": "work",
                "owner_conflict_kind": "alias_claimed",
            })
        );
    }

    #[test]
    fn emit_outcome_includes_detail_for_provider_request_rejected() {
        let (root, paths, context) = fixture(
            "refused_detail",
            r#"{"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}}"#,
        );
        let prepared = prepare::prepare(
            json!({"name":"refused_detail", "day":"20260101"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();
        let error = stage_error(
            "generate",
            "runtime",
            &prepared,
            "the local endpoint rejected the request".to_owned(),
        );
        let response_val = test_support::refused_response_value(
            Some("provider_request_rejected"),
            true,
            false,
            "local",
            "the local endpoint rejected the request",
        );
        let solstone_core_generate::GenerateResponse::Refused(response) =
            solstone_core_generate::decode_one_shot_response(&response_val.to_string()).unwrap()
        else {
            panic!("expected Refused");
        };
        let mut output = Vec::new();
        emit_outcome(
            &mut output,
            RuntimeOutcome::GenerateRefused {
                error,
                response: Box::new(response),
            },
        );
        let evts = events(&output);
        assert_eq!(evts.len(), 1);
        assert_eq!(evts[0]["reason_code"], "provider_request_rejected");
        assert_eq!(evts[0]["detail"], "the local endpoint rejected the request");
        assert_eq!(evts[0]["retryable"], true);
        assert_eq!(evts[0]["blocking"], false);
        let _ = root;
    }

    #[test]
    fn emit_outcome_omits_detail_for_other_refusals() {
        let (root, paths, context) = fixture(
            "refused_other",
            r#"{"type":"generate","max_output_tokens":1024, "load":{"transcripts":false}}"#,
        );
        let prepared = prepare::prepare(
            json!({"name":"refused_other", "day":"20260101"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();
        let error = stage_error(
            "generate",
            "runtime",
            &prepared,
            "context budget exceeded".to_owned(),
        );
        let response_val = test_support::refused_response_value(
            Some("context_budget_exceeded"),
            false,
            true,
            "local",
            "context budget exceeded",
        );
        let solstone_core_generate::GenerateResponse::Refused(response) =
            solstone_core_generate::decode_one_shot_response(&response_val.to_string()).unwrap()
        else {
            panic!("expected Refused");
        };
        let mut output = Vec::new();
        emit_outcome(
            &mut output,
            RuntimeOutcome::GenerateRefused {
                error,
                response: Box::new(response),
            },
        );
        let evts = events(&output);
        assert_eq!(evts.len(), 1);
        assert_eq!(evts[0]["reason_code"], "context_budget_exceeded");
        assert_eq!(evts[0].get("detail"), None);
        let _ = root;
    }

    #[test]
    fn emit_outcome_finished_has_no_day_key() {
        let outcome = RuntimeOutcome::Finished {
            output: "test output".to_owned(),
            disposition: CommitDisposition::RejectedNoMutation,
            usage: None,
            degraded: None,
            output_changed: None,
        };
        let mut output = Vec::new();
        emit_outcome(&mut output, outcome);
        let evts = events(&output);
        assert_eq!(evts.len(), 1);
        assert_eq!(evts[0]["event"], "finish");
        assert_eq!(evts[0].get("day"), None);
    }

    #[test]
    fn emit_outcome_output_changed_field() {
        // 1. Some(true)
        let outcome_true = RuntimeOutcome::Finished {
            output: "output".to_owned(),
            disposition: CommitDisposition::Written,
            usage: None,
            degraded: None,
            output_changed: Some(true),
        };
        let mut out = Vec::new();
        emit_outcome(&mut out, outcome_true);
        let evts = events(&out);
        assert_eq!(evts[0]["output_changed"], true);

        // 2. Some(false)
        let outcome_false = RuntimeOutcome::Finished {
            output: "output".to_owned(),
            disposition: CommitDisposition::Written,
            usage: None,
            degraded: None,
            output_changed: Some(false),
        };
        let mut out = Vec::new();
        emit_outcome(&mut out, outcome_false);
        let evts = events(&out);
        assert_eq!(evts[0]["output_changed"], false);

        // 3. None omits the field
        let outcome_none = RuntimeOutcome::Finished {
            output: "output".to_owned(),
            disposition: CommitDisposition::CommittedNoOutput,
            usage: None,
            degraded: None,
            output_changed: None,
        };
        let mut out = Vec::new();
        emit_outcome(&mut out, outcome_none);
        let evts = events(&out);
        assert_eq!(evts[0].get("output_changed"), None);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn published_output_changed_body_indexes_and_is_searchable() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        let client = OneShotClient::at_path(test_support::one_shot_stub(
            root.path(),
            "unique published sentence for testing search",
        ));
        solstone_core_indexer_store::scan::scan_journal(&context.journal, false).unwrap();
        let lease = solstone_core_journal_io::hold_lock(
            solstone_core_indexer_store::db::db_path(&context.journal),
            Default::default(),
        )
        .unwrap();
        let mut output = Vec::new();
        run_lines(
            Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
            &mut output,
            &paths,
            &context,
            Ok(&client),
        );
        let evts = events(&output);
        let finish = evts.iter().find(|e| e["event"] == "finish").unwrap();
        assert_eq!(finish["output_changed"], true);
        let attempts: Vec<_> = evts
            .iter()
            .filter(|e| e["event"] == "index.enqueue")
            .collect();
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0]["outcome"], "queued");
        assert_eq!(attempts[0]["path"], "20260101/talents/plain.md");
        assert_eq!(
            solstone_core_indexer_store::todo::inspect(&context.journal)
                .unwrap()
                .keys,
            ["20260101/talents/plain.md"]
        );
        drop(lease);

        let ref_date = jiff::civil::date(2026, 1, 1);
        solstone_core_indexer_store::todo::drain(&context.journal, Default::default()).unwrap();
        let search_res = solstone_core_indexer_query::search(
            &context.journal,
            solstone_core_indexer_query::OwnerBoundary,
            &solstone_core_indexer_query::SearchRequest::new("testing search", Default::default()),
            ref_date,
        )
        .expect("search should succeed");
        assert_eq!(search_res.results.len(), 1);
        assert!(
            search_res.results[0]
                .text
                .contains("unique published sentence")
        );
        let check =
            solstone_core_indexer_store::scan::scan_journal(&context.journal, false).unwrap();
        assert_eq!((check.indexed, check.removed), (0, 0));
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn published_output_unchanged_body_and_provenance_skips_indexing() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        let client = OneShotClient::at_path(test_support::one_shot_stub(
            root.path(),
            "first and second body identical",
        ));
        let mut output1 = Vec::new();
        run_lines(
            Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
            &mut output1,
            &paths,
            &context,
            Ok(&client),
        );
        let evts1 = events(&output1);
        let finish1 = evts1.iter().find(|e| e["event"] == "finish").unwrap();
        assert_eq!(finish1["output_changed"], true);

        let mut output2 = Vec::new();
        run_lines(
            Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
            &mut output2,
            &paths,
            &context,
            Ok(&client),
        );
        let evts2 = events(&output2);
        let finish2 = evts2.iter().find(|e| e["event"] == "finish").unwrap();
        assert_eq!(finish2["output_changed"], false);
        let attempts2: Vec<_> = evts2
            .iter()
            .filter(|e| e["event"] == "index.enqueue")
            .collect();
        assert_eq!(attempts2.len(), 0);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn published_output_provenance_only_change_indexes_and_marks_changed() {
        use solstone_core_format::agent_memory::{Coordinate, Origin, OriginKind, SourceKey};
        use solstone_core_format::content::ConsumedOriginal;

        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        let client =
            OneShotClient::at_path(test_support::one_shot_stub(root.path(), "stable body text"));
        let mut output1 = Vec::new();
        run_lines(
            Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
            &mut output1,
            &paths,
            &context,
            Ok(&client),
        );
        let evts1 = events(&output1);
        let finish1 = evts1.iter().find(|e| e["event"] == "finish").unwrap();
        assert_eq!(finish1["output_changed"], true);

        let source_key = SourceKey::from_verified_id("source-prov");
        let coordinate = Coordinate {
            day: "20260101".to_owned(),
            stream: format!("agent-memory-{}", source_key.component()),
            segment: "010203_1".to_owned(),
        };
        let original = ConsumedOriginal {
            origin: Origin {
                kind: OriginKind::AgentMemory,
                source_key,
                creation_label: "prov test".to_owned(),
                created_at: "2026-01-01T01:02:03Z".parse::<jiff::Timestamp>().unwrap(),
                stream: coordinate.stream.clone(),
                segment: coordinate.segment.clone(),
                key: None,
            },
            coordinate,
        };
        let mut prepared = prepare::prepare(
            json!({"name": "plain", "day": "20260101", "prompt": "hello"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &context,
            prepare::PrepareMode::Execute,
        )
        .unwrap();
        prepared.config.insert(
            "_memory_sources".to_owned(),
            serde_json::to_value(&[original]).unwrap(),
        );
        let mut output2 = Vec::new();
        let outcome = generate_and_write(
            &mut prepared,
            &context,
            &client,
            &mut output2,
            None,
            &solstone_core_generate::Cancellation::never(),
        );
        emit_outcome(&mut output2, outcome);
        let evts2 = events(&output2);
        let finish2 = evts2.iter().find(|e| e["event"] == "finish").unwrap();
        assert_eq!(finish2["output_changed"], true);
        let attempts2: Vec<_> = evts2
            .iter()
            .filter(|e| e["event"] == "index.enqueue")
            .collect();
        assert_eq!(attempts2.len(), 1);
        assert_eq!(attempts2[0]["outcome"], "queued");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn story_participation_and_skip_finish_omit_output_changed() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"test-model"}},"talent_overrides":{"talent.system.plain":{"disabled":true}}}"#,
        )
        .unwrap();
        let client = OneShotClient::at_path(test_support::one_shot_stub(root.path(), "generated"));
        let mut skipped_output = Vec::new();
        run_lines(
            Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
            &mut skipped_output,
            &paths,
            &context,
            Ok(&client),
        );
        let skipped_events = events(&skipped_output);
        let skip_finish = skipped_events
            .iter()
            .find(|e| e["event"] == "finish")
            .unwrap();
        assert_eq!(skip_finish.get("output_changed"), None);
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn published_output_same_second_replaces_and_is_searchable() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        let output_path = context.journal.join("chronicle/20260101/talents/plain.md");
        let ref_date = jiff::civil::date(2026, 1, 1);

        let mut iter = 0;
        loop {
            iter += 1;
            assert!(
                iter <= 10,
                "did not observe same-second execution in 10 attempts"
            );
            let client1 = OneShotClient::at_path(test_support::one_shot_stub(
                root.path(),
                &format!("first iteration text {iter}"),
            ));
            let mut output1 = Vec::new();
            run_lines(
                Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
                &mut output1,
                &paths,
                &context,
                Ok(&client1),
            );
            let mtime1 = fs::metadata(&output_path).unwrap().modified().unwrap();
            let duration1 = mtime1
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            let client2 = OneShotClient::at_path(test_support::one_shot_stub(
                root.path(),
                &format!("second iteration text {iter}"),
            ));
            let mut output2 = Vec::new();
            run_lines(
                Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
                &mut output2,
                &paths,
                &context,
                Ok(&client2),
            );
            let mtime2 = fs::metadata(&output_path).unwrap().modified().unwrap();
            let duration2 = mtime2
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            if duration1 == duration2 {
                solstone_core_indexer_store::todo::drain(&context.journal, Default::default())
                    .unwrap();
                let search_res = solstone_core_indexer_query::search(
                    &context.journal,
                    solstone_core_indexer_query::OwnerBoundary,
                    &solstone_core_indexer_query::SearchRequest::new(
                        format!("second iteration text {iter}"),
                        Default::default(),
                    ),
                    ref_date,
                )
                .expect("search should succeed");
                assert_eq!(search_res.results.len(), 1);
                assert!(
                    search_res.results[0]
                        .text
                        .contains(&format!("second iteration text {iter}"))
                );
                break;
            }
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn published_output_index_failure_warns_and_preserves_output_and_finishes() {
        let (root, paths, context) = fixture(
            "plain",
            r#"{
"type":"generate","max_output_tokens":1024, "output":"md", "load":{"transcripts":false}
}"#,
        );
        fs::write(context.journal.join("indexer"), b"not a directory").unwrap();

        let client = OneShotClient::at_path(test_support::one_shot_stub(
            root.path(),
            "surviving output text",
        ));
        let mut output = Vec::new();
        run_lines(
            Cursor::new("{\"name\":\"plain\",\"day\":\"20260101\",\"prompt\":\"hello\"}\n"),
            &mut output,
            &paths,
            &context,
            Ok(&client),
        );
        let evts = events(&output);
        let finish = evts.iter().find(|e| e["event"] == "finish").unwrap();
        assert_eq!(finish["output_changed"], true);
        assert!(!evts.iter().any(|e| e["event"] == "error"));

        let attempts: Vec<_> = evts
            .iter()
            .filter(|e| e["event"] == "index.enqueue")
            .collect();
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0]["outcome"], "failed");
        assert!(attempts[0].get("cause").is_some());

        let saved = fs::read_to_string(context.journal.join("chronicle/20260101/talents/plain.md"))
            .unwrap();
        assert_eq!(saved, "surviving output text");
    }
}

/// Where a story's plan carries the segments its run read.
pub(crate) const READ_SEGMENTS: &str = "_read_segments";

/// Whether an activity record's segments are no longer the ones a talent run
/// read (`read`): a recording it covered went to the trash, or came back,
/// while it ran. Its output then describes something the record no longer is,
/// so it isn't applied; the trash has asked for the activity to be run again.
/// A run that says nothing of what it read is applied as before.
pub(crate) fn segments_changed(
    record: &serde_json::Map<String, serde_json::Value>,
    read: Option<&serde_json::Value>,
) -> bool {
    read.is_some_and(|read| record.get("segments") != Some(read))
}

#[cfg(test)]
mod segments_changed_tests {
    use serde_json::json;

    #[test]
    fn a_run_over_segments_the_record_no_longer_names_is_not_applied() {
        let record = json!({"segments": ["090000_300", "091000_300"]});
        let record = record.as_object().unwrap();
        assert!(super::segments_changed(
            record,
            Some(&json!(["090000_300", "090500_300", "091000_300"]))
        ));
        assert!(!super::segments_changed(
            record,
            Some(&json!(["090000_300", "091000_300"]))
        ));
        assert!(!super::segments_changed(record, None));
    }
}

#[cfg(test)]
mod entity_detection_trust_retry_tests {
    use super::*;
    use solstone_core_generate::{
        GeneratedResponse, ReasonCode, ReasonCodeValue, RefusalReason, UnknownReasonCode,
    };
    use solstone_core_system::work_retry::{self, Unit};
    use solstone_core_talent_cli::preview::{PreviewRequest, PromptPreview};
    use std::fs;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, mpsc};
    use std::time::Duration;

    fn detection_fixture(
        inline: bool,
    ) -> (
        tempfile::TempDir,
        prepare::RuntimePaths,
        ExecutionContext,
        Unit,
        Map<String, Value>,
    ) {
        let root = tempfile::tempdir().unwrap();
        let paths = prepare::RuntimePaths {
            talent_root: root.path().join("talent"),
            apps_root: root.path().join("apps"),
            templates_dir: root.path().join("templates"),
        };
        for dir in [&paths.talent_root, &paths.apps_root, &paths.templates_dir] {
            fs::create_dir_all(dir).unwrap();
        }
        let talent_file = paths.apps_root.join("entities/talent/detection.md");
        fs::create_dir_all(talent_file.parent().unwrap()).unwrap();
        fs::write(
            talent_file,
            "{\n\"type\":\"generate\",\"schedule\":\"segment\",\"output\":\"json\",\"max_output_tokens\":1024,\"hook\":{\"pre\":\"entities:detection\"},\"load\":{\"transcripts\":true,\"percepts\":false,\"talents\":false}\n}\n{{detection_packet}}",
        )
        .unwrap();
        let context = ExecutionContext {
            journal: root.path().join("journal"),
        };
        fs::create_dir_all(context.journal.join("config")).unwrap();
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"test-model"}}}"#,
        )
        .unwrap();
        fs::create_dir_all(context.journal.join("facets/work")).unwrap();
        fs::write(
            context.journal.join("facets/work/facet.json"),
            r#"{"name":"work","description":"Work projects"}"#,
        )
        .unwrap();
        let segment_dir = context.journal.join("chronicle/20261209/desktop/090000_60");
        fs::create_dir_all(segment_dir.join("talents")).unwrap();
        let sense = if inline {
            r#"{"density":"active","content_type":"work","facets":[{"facet":"work","activity":"Design review","level":"high"}],"entities":[{"name":"Ada","facet":"work","context":"Reviewed design","level":"high","type":"person"}]}"#
        } else {
            r#"{"density":"active","content_type":"work","facets":[{"facet":"work","activity":"Design review","level":"high"}],"entities":[{"name":"Ada","context":"Reviewed design","level":"high","type":"person"}]}"#
        };
        fs::write(segment_dir.join("talents/sense.json"), sense).unwrap();
        fs::write(
            segment_dir.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"Ada joined the work design review today.\"}\n",
        )
        .unwrap();
        let unit = Unit::Segment {
            day: "20261209".into(),
            stream: "desktop".into(),
            segment: "090000_60".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        let request = json!({
            "name": "entities:detection",
            "use_id": "test-detection-use",
            "day": "20261209",
            "stream": "desktop",
            "segment": "090000_60",
            "output": "json",
            "output_path": segment_dir.join("talents/_entities_detection.json"),
            "_work_unit": unit,
        })
        .as_object()
        .unwrap()
        .clone();
        (root, paths, context, unit, request)
    }

    fn generated_detection_response() -> GenerateResponse {
        GenerateResponse::Generated(Box::new(GeneratedResponse {
            id: None,
            text: r#"{"detections":[{"name":"Ada","facet":"work","description":"Reviewed design","centrality":"high"}]}"#.into(),
            model: "test-model".into(),
            finish_reason: "stop".into(),
            usage: json!({}),
            thinking: None,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: vec![],
        }))
    }

    fn hold_entity_trust_on_thread(
        journal: &Path,
    ) -> (mpsc::Sender<()>, std::thread::JoinHandle<()>) {
        let journal = journal.to_path_buf();
        let (ready_tx, ready_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            let _guard = solstone_core_entity::hold_entity_trust_lock(&journal).unwrap();
            let _ = ready_tx.send(());
            let _ = release_rx.recv();
        });
        ready_rx.recv().unwrap();
        (release_tx, handle)
    }

    fn reason_code_value(code: &str) -> ReasonCodeValue {
        match ReasonCode::new(code) {
            Ok(code) => ReasonCodeValue::Known(code),
            Err(_) => ReasonCodeValue::Unknown(UnknownReasonCode {
                received: code.to_owned(),
                canonical: ReasonCode::new("unknown").expect("unknown code"),
            }),
        }
    }

    #[test]
    fn stage_error_reason_codes_distinguish_trust_lock_busy_and_unit_claimed() {
        assert_eq!(
            StageError::trust_lock_busy(
                "build",
                "entities:detection",
                "entities:detection",
                "busy"
            )
            .reason_code(),
            "trust_lock_busy"
        );
        assert_eq!(
            StageError::unit_claimed("retry", "execution_claim", "entities:detection", "busy")
                .reason_code(),
            "unit_claimed"
        );
        assert_eq!(
            StageError::new(
                "write-intent",
                "entities:detection",
                "entities:detection",
                "err"
            )
            .reason_code(),
            "talent_stage_failed"
        );
    }

    #[test]
    fn pre_generate_probe_fast_fails_without_model_call_releases_lock_before_generate_and_recovers()
    {
        let (_root, paths, context, unit, request) = detection_fixture(false);
        let id = unit.id().unwrap();
        let record_path = context
            .journal
            .join("health/work-retry")
            .join(format!("{id}.json"));

        // 1. Hold entity-trust on another thread: pre-generate probe fails fast with 0 Generate calls.
        let (release_tx, holder) = hold_entity_trust_on_thread(&context.journal);
        let calls = AtomicUsize::new(0);
        let executor = |_: &GenerateRequest| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(generated_detection_response())
        };
        let outcome = crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
            execute_request(
                request.clone(),
                &paths,
                &context,
                &executor,
                &mut Vec::new(),
                &solstone_core_generate::Cancellation::never(),
            )
        });
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        match outcome {
            RuntimeOutcome::StageFailed(error) => {
                assert_eq!(error.reason_code(), "trust_lock_busy");
            }
            other => panic!("expected trust_lock_busy StageFailed, got {other:?}"),
        }
        let rec = work_retry::read(&context.journal, &id).unwrap().unwrap();
        assert!(!rec.held);
        assert_eq!(rec.reason, "trust_lock_busy");
        assert!(rec.next_retry_ms.is_some());
        assert!(record_path.is_file());

        // Release the lock.
        let _ = release_tx.send(());
        holder.join().unwrap();

        // 2. Retry once lock is free: verify lock is NOT held during GenerateExecutor,
        //    facet detection writes cleanly, and the pure transient record is unlinked.
        let journal_for_probe = context.journal.clone();
        let concurrent_probe_ok = Arc::new(AtomicBool::new(false));
        let probe_flag = Arc::clone(&concurrent_probe_ok);
        let executor_probing_lock = move |_: &GenerateRequest| {
            let j = journal_for_probe.clone();
            let acquired = std::thread::spawn(move || {
                solstone_core_entity::try_hold_entity_trust_lock(&j, Duration::ZERO).is_ok()
            })
            .join()
            .unwrap();
            probe_flag.store(acquired, Ordering::SeqCst);
            Ok(generated_detection_response())
        };
        let outcome = crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
            execute_request(
                request,
                &paths,
                &context,
                &executor_probing_lock,
                &mut Vec::new(),
                &solstone_core_generate::Cancellation::never(),
            )
        });
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "expected Finished, got {outcome:?}"
        );
        assert!(
            concurrent_probe_ok.load(Ordering::SeqCst),
            "entity-trust must be dropped before GenerateExecutor begins"
        );
        assert!(
            !record_path.exists(),
            "pure transient retry record must be unlinked on clean recovery"
        );
        let detected =
            solstone_core_facets::read_detected_entities(&context.journal, "work", "20261209")
                .unwrap();
        assert_eq!(detected.len(), 1);
    }

    #[test]
    fn pre_generate_probe_skips_inline_and_dry_run_preview_and_honors_cancellation_and_failures() {
        // 1. Inline detection skips the pre-generate probe even while entity-trust is actively held.
        let (_root_i, _paths_i, context_i, _unit_i, _req_i) = detection_fixture(true);
        let (release_i, holder_i) = hold_entity_trust_on_thread(&context_i.journal);
        let mut prepared_inline = PreparedTalent::new(
            "entities:detection".into(),
            json!({"day": "20261209", "stream": "desktop", "segment": "090000_60"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let inline_state = crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
            crate::entities::detection::build_cancellable(
                &mut prepared_inline,
                &context_i,
                &solstone_core_generate::Cancellation::never(),
            )
        });
        assert!(
            inline_state.is_ok(),
            "inline detection must skip pre-generate probe even while entity-trust is held: {inline_state:?}"
        );
        let _ = release_i.send(());
        holder_i.join().unwrap();

        // 2. Read-only prompt preview (DRY_RUN_KEY = true) neither creates entity-trust.lock
        //    on a clean journal nor blocks/fails while entity-trust is actively held.
        let (_root_p, paths_p, context_p, _unit_p, _req_p) = detection_fixture(false);
        let preview_req = PreviewRequest {
            name: "entities:detection".into(),
            day: Some("20261209".into()),
            segment: Some("090000_60".into()),
            facet: None,
            activity: None,
        };
        let clean_preview =
            crate::assemble::assemble_prompt_preview(&preview_req, &paths_p, &context_p);
        assert!(
            matches!(clean_preview, PromptPreview::Assembled { .. }),
            "clean preview failed: {clean_preview:?}"
        );
        assert!(
            !context_p
                .journal
                .join("health/locks/entity-trust.lock")
                .exists(),
            "read-only prompt preview must not create entity-trust.lock"
        );
        let (release_p, holder_p) = hold_entity_trust_on_thread(&context_p.journal);
        let held_preview = crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
            crate::assemble::assemble_prompt_preview(&preview_req, &paths_p, &context_p)
        });
        assert!(
            matches!(held_preview, PromptPreview::Assembled { .. }),
            "prompt preview must succeed even while entity-trust is held: {held_preview:?}"
        );
        let _ = release_p.send(());
        holder_p.join().unwrap();

        // 3. Cancellation before entering build and during/after the probe window both return
        //    RuntimeOutcome::Cancelled without mutating health/work-retry.
        let (_root_c, paths_c, context_c, unit_c, req_c) = detection_fixture(false);
        let id_c = unit_c.id().unwrap();
        let mut prepared_cancel = PreparedTalent::new(
            "entities:detection".into(),
            json!({"day": "20261209", "stream": "desktop", "segment": "090000_60"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let already_cancelled = || true;
        let pre_cancel = crate::entities::detection::build_cancellable(
            &mut prepared_cancel,
            &context_c,
            &solstone_core_generate::Cancellation::from_fn(&already_cancelled),
        );
        assert!(matches!(pre_cancel, Err(RuntimeOutcome::Cancelled)));

        let mid_cancel = Arc::new(AtomicBool::new(false));
        let mid_cancel_set = Arc::clone(&mid_cancel);
        let mid_cancel_read = Arc::clone(&mid_cancel);
        let check = move || mid_cancel_read.load(Ordering::SeqCst);
        let calls = AtomicUsize::new(0);
        let executor = |_: &GenerateRequest| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(generated_detection_response())
        };
        let post_probe_cancel =
            crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
                crate::entities::detection::with_test_after_probe_hook(
                    move || {
                        mid_cancel_set.store(true, Ordering::SeqCst);
                    },
                    || {
                        execute_request(
                            req_c,
                            &paths_c,
                            &context_c,
                            &executor,
                            &mut Vec::new(),
                            &solstone_core_generate::Cancellation::from_fn(&check),
                        )
                    },
                )
            });
        assert!(matches!(post_probe_cancel, RuntimeOutcome::Cancelled));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(
            work_retry::read(&context_c.journal, &id_c)
                .unwrap()
                .is_none()
        );

        // 4. Non-timeout TrustLockError::Failed (blocked lock directory) fails as talent_stage_failed
        //    and immediately records held: true.
        let (_root_f, paths_f, context_f, unit_f, req_f) = detection_fixture(false);
        let id_f = unit_f.id().unwrap();
        fs::create_dir_all(context_f.journal.join("health")).unwrap();
        fs::write(context_f.journal.join("health/locks"), b"not-a-dir").unwrap();
        let failed_outcome =
            crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
                execute_request(
                    req_f,
                    &paths_f,
                    &context_f,
                    &executor,
                    &mut Vec::new(),
                    &solstone_core_generate::Cancellation::never(),
                )
            });
        match failed_outcome {
            RuntimeOutcome::StageFailed(error) => {
                assert_eq!(error.reason_code(), "talent_stage_failed");
            }
            other => panic!("expected talent_stage_failed, got {other:?}"),
        }
        let rec_f = work_retry::read(&context_f.journal, &id_f)
            .unwrap()
            .unwrap();
        assert!(rec_f.held);
        assert_eq!(rec_f.reason, "talent_stage_failed");

        // 5. Non-timeout write-intent error (counts.errored > 0) fails as talent_stage_failed
        //    and immediately records held: true.
        let (_root_w, paths_w, context_w, unit_w, req_w) = detection_fixture(true);
        let id_w = unit_w.id().unwrap();
        fs::write(context_w.journal.join("facets/work/entities"), b"not-a-dir").unwrap();
        let write_err = execute_request(
            req_w,
            &paths_w,
            &context_w,
            &executor,
            &mut Vec::new(),
            &solstone_core_generate::Cancellation::never(),
        );
        match write_err {
            RuntimeOutcome::StageFailed(error) => {
                assert_eq!(error.reason_code(), "talent_stage_failed");
            }
            other => panic!("expected talent_stage_failed on upsert error, got {other:?}"),
        }
        let rec_w = work_retry::read(&context_w.journal, &id_w)
            .unwrap()
            .unwrap();
        assert!(rec_w.held);
        assert_eq!(rec_w.reason, "talent_stage_failed");
    }

    #[test]
    fn held_unit_retry_hitting_trust_lock_busy_transitions_to_bounded_transient_retry() {
        let (_root, paths, context, unit, mut request) = detection_fixture(false);
        let id = unit.id().unwrap();
        let input = work_retry::input::current(&context.journal, &unit).unwrap();
        work_retry::observe_held(&context.journal, &unit, "talent_stage_failed", &input).unwrap();
        let owner_ask = work_retry::request(&context.journal, &unit).unwrap();
        let grant = work_retry::read(&context.journal, &id)
            .unwrap()
            .unwrap()
            .permission(&input, work_retry::DECLARED_FIXES)
            .unwrap();
        request.insert("_work_retry".into(), serde_json::to_value(&grant).unwrap());

        let (release_tx, holder) = hold_entity_trust_on_thread(&context.journal);
        let calls = AtomicUsize::new(0);
        let executor = |_: &GenerateRequest| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(generated_detection_response())
        };
        let outcome = crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
            execute_request(
                request,
                &paths,
                &context,
                &executor,
                &mut Vec::new(),
                &solstone_core_generate::Cancellation::never(),
            )
        });
        let _ = release_tx.send(());
        holder.join().unwrap();

        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(matches!(
            outcome,
            RuntimeOutcome::StageFailed(ref e) if e.reason_code() == "trust_lock_busy"
        ));
        let rec = work_retry::read(&context.journal, &id).unwrap().unwrap();
        assert!(!rec.held);
        assert!(rec.is_pending_transient_retry());
        assert_eq!(rec.reason, "trust_lock_busy");
        assert_eq!(rec.failure_count(), 1);
        assert_eq!(rec.owner, None);
        assert_eq!(rec.attempt, None);
        assert!(rec.consumed.contains(&format!("owner:{owner_ask}")));
    }

    #[test]
    fn generate_refused_extraction_postpones_deferrals_and_holds_non_deferrals_empty_and_spoofed_codes()
     {
        let now = jiff::Timestamp::now().as_millisecond();

        // 1. ConfidentialAccessEnded postpones existing pending transient retry (+900_000 ms).
        let (_r1, paths1, context1, unit1, req1) = detection_fixture(false);
        let id1 = unit1.id().unwrap();
        let input1 = work_retry::input::current(&context1.journal, &unit1).unwrap();
        work_retry::record_transient_retry_checked(
            &context1.journal,
            &unit1,
            &input1,
            "trust_lock_busy",
            now - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        let exec_conf = |_: &GenerateRequest| {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::ProviderResponseInvalid,
                reason_code: Some(reason_code_value("confidential_access_ended")),
                retryable: false,
                blocking: true,
                reset_at_ms: None,
                provider: Some("test".into()),
                detail: "ended".into(),
            }))
        };
        let _ = crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
            execute_request(
                req1,
                &paths1,
                &context1,
                &exec_conf,
                &mut Vec::new(),
                &solstone_core_generate::Cancellation::never(),
            )
        });
        let rec1 = work_retry::read(&context1.journal, &id1).unwrap().unwrap();
        assert!(!rec1.held);
        assert_eq!(rec1.failure_count(), 1);
        assert!(rec1.next_retry_ms.unwrap() >= now + 890_000);

        // 2. LocalCapacityExhausted { retryable: true } postpones existing pending transient retry (+120_000 ms).
        let (_r2, paths2, context2, unit2, req2) = detection_fixture(false);
        let id2 = unit2.id().unwrap();
        let input2 = work_retry::input::current(&context2.journal, &unit2).unwrap();
        work_retry::record_transient_retry_checked(
            &context2.journal,
            &unit2,
            &input2,
            "trust_lock_busy",
            now - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        let exec_cap_retry = |_: &GenerateRequest| {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::ProviderResponseInvalid,
                reason_code: Some(reason_code_value("local_capacity_exhausted")),
                retryable: true,
                blocking: false,
                reset_at_ms: None,
                provider: Some("test".into()),
                detail: "busy".into(),
            }))
        };
        let _ = crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
            execute_request(
                req2,
                &paths2,
                &context2,
                &exec_cap_retry,
                &mut Vec::new(),
                &solstone_core_generate::Cancellation::never(),
            )
        });
        let rec2 = work_retry::read(&context2.journal, &id2).unwrap().unwrap();
        assert!(!rec2.held);
        assert_eq!(rec2.failure_count(), 1);
        assert!(rec2.next_retry_ms.unwrap() >= now + 110_000);

        // 3. Negative twins: retryable: false, None, Unknown(""), and spoofed Unknown("trust_lock_busy")
        //    all escalate to readable held: true records with the expected reason.
        for (code, expected_reason) in [
            (Some("local_capacity_exhausted"), "local_capacity_exhausted"),
            (None, "talent_stage_failed"),
            (Some(""), "talent_stage_failed"),
            (Some("trust_lock_busy"), "trust_lock_busy"),
        ] {
            let (_r, paths, context, unit, req) = detection_fixture(false);
            let id = unit.id().unwrap();
            let input = work_retry::input::current(&context.journal, &unit).unwrap();
            work_retry::record_transient_retry_checked(
                &context.journal,
                &unit,
                &input,
                "trust_lock_busy",
                now - 300_000,
                &|| Ok(()),
            )
            .unwrap();
            let exec = move |_: &GenerateRequest| {
                Ok(GenerateResponse::Refused(RefusedResponse {
                    id: None,
                    reason: RefusalReason::ProviderResponseInvalid,
                    reason_code: code.map(reason_code_value),
                    retryable: false,
                    blocking: false,
                    reset_at_ms: None,
                    provider: Some("test".into()),
                    detail: "refused".into(),
                }))
            };
            let _ = crate::entities::detection::with_test_probe_wait(Duration::ZERO, || {
                execute_request(
                    req,
                    &paths,
                    &context,
                    &exec,
                    &mut Vec::new(),
                    &solstone_core_generate::Cancellation::never(),
                )
            });
            let rec = work_retry::read_typed(&context.journal, &id)
                .expect("record must remain readable")
                .expect("record must exist");
            assert!(rec.held, "case {code:?} must escalate to held");
            assert_eq!(rec.next_retry_ms, None);
            assert_eq!(rec.reason, expected_reason);
        }
    }

    #[test]
    fn execution_claim_contention_returns_unit_claimed_without_touching_retry_record() {
        let (_root, paths, context, unit, request) = detection_fixture(false);
        let id = unit.id().unwrap();
        let input = work_retry::input::current(&context.journal, &unit).unwrap();
        let t0 = 1_760_000_000_000_i64;
        work_retry::record_transient_retry_checked(
            &context.journal,
            &unit,
            &input,
            "trust_lock_busy",
            t0,
            &|| Ok(()),
        )
        .unwrap();
        let before = work_retry::read(&context.journal, &id).unwrap().unwrap();
        let _claim = work_retry::execution_claim(&context.journal, &unit).unwrap();
        let calls = AtomicUsize::new(0);
        let executor = |_: &GenerateRequest| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(generated_detection_response())
        };
        let outcome = execute_request(
            request,
            &paths,
            &context,
            &executor,
            &mut Vec::new(),
            &solstone_core_generate::Cancellation::never(),
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        match outcome {
            RuntimeOutcome::StageFailed(error) => {
                assert_eq!(error.reason_code(), "unit_claimed");
            }
            other => panic!("expected unit_claimed StageFailed, got {other:?}"),
        }
        assert_eq!(
            work_retry::read(&context.journal, &id).unwrap().unwrap(),
            before
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn write_intent_trust_lock_contention_returns_trust_lock_busy_and_records_transient_retry() {
        for hold_facet_lock in [false, true] {
            let (_root, paths, context, unit, request) = detection_fixture(true);
            let id = unit.id().unwrap();
            let _raw_lock = if hold_facet_lock {
                solstone_core_facets::hold_facet_trust_lock_raw_for_test(&context.journal).unwrap()
            } else {
                solstone_core_entity::hold_entity_trust_lock_raw_for_test(&context.journal).unwrap()
            };
            let calls = AtomicUsize::new(0);
            let executor = |_: &GenerateRequest| {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(generated_detection_response())
            };
            let outcome = execute_request(
                request,
                &paths,
                &context,
                &executor,
                &mut Vec::new(),
                &solstone_core_generate::Cancellation::never(),
            );
            assert_eq!(calls.load(Ordering::SeqCst), 0);
            match outcome {
                RuntimeOutcome::StageFailed(error) => {
                    assert_eq!(
                        error.reason_code(),
                        "trust_lock_busy",
                        "hold_facet_lock={hold_facet_lock}"
                    );
                }
                other => panic!(
                    "expected trust_lock_busy on write-intent timeout (hold_facet_lock={hold_facet_lock}), got {other:?}"
                ),
            }
            let rec = work_retry::read(&context.journal, &id).unwrap().unwrap();
            assert!(!rec.held);
            assert!(rec.is_pending_transient_retry());
            assert_eq!(rec.reason, "trust_lock_busy");
            assert_eq!(rec.failure_count(), 1);
        }
    }

    #[test]
    fn journal_owner_treats_first_and_second_person_pronouns_as_owner_without_entering_forms() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera","preferred_name":"Myself"}}"#,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root.path(),
            "jordan_rivera",
            &json!({
                "id": "jordan_rivera",
                "name": "Jordan Rivera",
                "type": "Person",
                "is_principal": true,
                "aka": ["Me", "Yourself", "Jordy"]
            }),
            None,
        )
        .unwrap();

        let owner = JournalOwner::load(root.path()).unwrap();
        for pronoun in ["me", "Me", "  MYSELF ", "I", "i", "you", "Yourself"] {
            assert_eq!(
                owner.actor(pronoun),
                NamedActor::Owner,
                "{pronoun} should classify as Owner"
            );
        }
        // Unrelated short names stay Other and never phonetically collide with pronouns.
        for other in ["May", "Don", "Mia", "Misel"] {
            assert_eq!(owner.actor(other), NamedActor::Other, "{other}");
            assert!(
                !owner.sounds_like(other),
                "{other} must not sounds_like owner"
            );
        }
        // Pronouns stripped from forms and single_word_targets even when stored in config/aka.
        assert!(owner.forms.iter().all(|f| !is_owner_self_pronoun(f)));
        assert!(
            owner
                .single_word_targets
                .iter()
                .all(|t| !is_owner_self_pronoun(t))
        );
        // Real owner forms still work.
        assert_eq!(owner.actor("Jordy"), NamedActor::Owner);
        assert!(owner.sounds_like("Jordie"));
    }

    /// A contact with no type is a person everywhere else, so it is one here too: the
    /// owner's first name could be theirs.
    #[test]
    fn a_contact_saved_with_no_type_is_still_a_person() {
        let save = |root: &Path, id: &str, value: Value| {
            let dir = root.join("entities").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("entity.json"), value.to_string()).unwrap();
        };
        for kind in [json!(null), json!(""), json!("person"), json!("Person")] {
            let root = tempfile::tempdir().unwrap();
            let root = root.path();
            save(
                root,
                "jordan",
                json!({"id":"jordan","name":"Jordan Rivera","type":"Person","is_principal":true}),
            );
            save(
                root,
                "other",
                json!({"id":"other","name":"Jordan Lee","type":kind}),
            );
            let owner = JournalOwner::load(root).unwrap();
            assert_eq!(owner.actor("Jordan Rivera"), NamedActor::Owner, "{kind}");
            assert_eq!(owner.actor("Jordan"), NamedActor::Other, "{kind}");
        }
        // A company of the same first word is nobody the owner could be mistaken for.
        let root = tempfile::tempdir().unwrap();
        save(
            root.path(),
            "jordan",
            json!({"id":"jordan","name":"Jordan Rivera","type":"Person","is_principal":true}),
        );
        save(
            root.path(),
            "co",
            json!({"id":"co","name":"Jordan Co","type":"Company"}),
        );
        let owner = JournalOwner::load(root.path()).unwrap();
        assert_eq!(owner.actor("Jordan"), NamedActor::Owner);
    }

    #[test]
    fn journal_owner_recognizes_polite_honorifics_and_guards_titled_and_colliding_colleagues() {
        // Japanese owner with no colliding colleague: polite matches Owner, role title stays Other.
        let root_ja = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            root_ja.path(),
            "tian_zhong",
            &json!({
                "id": "tian_zhong",
                "name": "田中",
                "type": "Person",
                "is_principal": true
            }),
            None,
        )
        .unwrap();
        let owner_ja = JournalOwner::load(root_ja.path()).unwrap();
        assert_eq!(owner_ja.actor("田中"), NamedActor::Owner);
        assert_eq!(owner_ja.actor("田中さん"), NamedActor::Owner);
        assert_eq!(owner_ja.actor("田中様"), NamedActor::Owner);
        assert_eq!(owner_ja.actor("田中部長"), NamedActor::Other);

        // Korean owner with multi-word name: full-name polite matches Owner, derived given-name polite and role titles stay Other.
        let root_ko = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            root_ko.path(),
            "gim_seo_yeon",
            &json!({
                "id": "gim_seo_yeon",
                "name": "김서연",
                "type": "Person",
                "is_principal": true,
                "aka": ["민수 김"]
            }),
            None,
        )
        .unwrap();
        let owner_ko = JournalOwner::load(root_ko.path()).unwrap();
        assert_eq!(owner_ko.actor("김서연님"), NamedActor::Owner);
        assert_eq!(owner_ko.actor("김서연 님"), NamedActor::Owner);
        assert_eq!(owner_ko.actor("김서연 씨"), NamedActor::Owner);
        assert_eq!(owner_ko.actor("김서연 과장님"), NamedActor::Other);
        assert_eq!(owner_ko.actor("민수님"), NamedActor::Other);
        assert_eq!(owner_ko.actor("민수 과장님"), NamedActor::Other);

        // Colleague sharing a base (including bare Korean title) blocks polite recognition on that base.
        let root_guard = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            root_guard.path(),
            "gim_min_su",
            &json!({
                "id": "gim_min_su",
                "name": "김민수",
                "type": "Person",
                "is_principal": true
            }),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root_guard.path(),
            "gim_min_su_gwa_jang",
            &json!({
                "id": "gim_min_su_gwa_jang",
                "name": "김민수 과장",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        let owner_guard = JournalOwner::load(root_guard.path()).unwrap();
        assert_eq!(owner_guard.actor("김민수"), NamedActor::Owner);
        assert_eq!(owner_guard.actor("김민수님"), NamedActor::Other);
        assert_eq!(owner_guard.actor("김민수 과장님"), NamedActor::Other);
        assert!(!owner_guard.sounds_like("김민수님"));
        assert!(!owner_guard.sounds_like("김민수 과장님"));

        // Multi-word owner: sounds_like must never swallow role-titled colleagues
        // or polite forms blocked by other_person_guard_bases (including
        // department-qualified colleagues).
        let root_ja_multi = tempfile::tempdir().unwrap();
        fs::create_dir_all(root_ja_multi.path().join("config")).unwrap();
        fs::write(
            root_ja_multi.path().join("config/journal.json"),
            json!({"identity": {"name": "長谷川 健太郎"}}).to_string(),
        )
        .unwrap();
        let owner_ja_no_colleague = JournalOwner::load(root_ja_multi.path()).unwrap();
        assert_eq!(
            owner_ja_no_colleague.actor("長谷川 健太郎部長"),
            NamedActor::Other
        );
        assert!(
            !owner_ja_no_colleague.sounds_like("長谷川 健太郎部長"),
            "role-titled colleague must never match multi-word owner via sounds_like"
        );
        assert!(
            !owner_ja_no_colleague.sounds_like("長谷川 健太郎営業部長"),
            "department-qualified colleague must never match owner via sounds_like"
        );
        assert_eq!(
            owner_ja_no_colleague.actor("長谷川 健太郎さん"),
            NamedActor::Owner
        );
        solstone_core_entity::save_entity_identity(
            root_ja_multi.path(),
            "colleague_bucho",
            &json!({
                "id": "colleague_bucho",
                "name": "長谷川 健太郎部長",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        let owner_ja_guarded = JournalOwner::load(root_ja_multi.path()).unwrap();
        assert_eq!(
            owner_ja_guarded.actor("長谷川 健太郎さん"),
            NamedActor::Other
        );
        assert!(
            !owner_ja_guarded.sounds_like("長谷川 健太郎さん"),
            "guarded polite form must not bypass actor via sounds_like"
        );

        let root_en_guard = tempfile::tempdir().unwrap();
        fs::create_dir_all(root_en_guard.path().join("config")).unwrap();
        fs::write(
            root_en_guard.path().join("config/journal.json"),
            json!({"identity": {"name": "Alice Smith"}}).to_string(),
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root_en_guard.path(),
            "alice_smith_dept",
            &json!({
                "id": "alice_smith_dept",
                "name": "Alice Smith 영업과장님",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        let owner_en_guarded = JournalOwner::load(root_en_guard.path()).unwrap();
        assert_eq!(owner_en_guarded.actor("Alice Smith님"), NamedActor::Other);
        assert!(
            !owner_en_guarded.sounds_like("Alice Smith님"),
            "department-qualified colleague must block owner polite match in both actor and sounds_like"
        );
        assert!(!owner_en_guarded.sounds_like("Alice Smith 과장님"));
        assert!(!owner_en_guarded.sounds_like("Alice Smith 部長"));

        // Parity with whole-journal `PoliteGuards`:
        // (a) principal with `aka: ["山田部長"]` + blocked `山田課長` must block
        //     `山田さん` in `actor`, `canonical_polite_form`, and `sounds_like`.
        let root_blocked_conflict = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            root_blocked_conflict.path(),
            "yamada_owner",
            &json!({
                "id": "yamada_owner",
                "name": "山田",
                "aka": ["山田部長"],
                "type": "Person",
                "is_principal": true
            }),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root_blocked_conflict.path(),
            "yamada_kacho",
            &json!({
                "id": "yamada_kacho",
                "name": "山田課長",
                "type": "Person",
                "blocked": true
            }),
            None,
        )
        .unwrap();
        let owner_conflict = JournalOwner::load(root_blocked_conflict.path()).unwrap();
        assert_eq!(owner_conflict.actor("山田"), NamedActor::Owner);
        assert_eq!(owner_conflict.actor("山田さん"), NamedActor::Other);
        assert_eq!(owner_conflict.canonical_polite_form("山田さん"), None);
        assert!(!owner_conflict.sounds_like("山田さん"));

        // (b) principal `김민수` + legacy untyped colleague `{"name": "김민수 과장"}`
        //     must block `김민수님` in `actor`, `canonical_polite_form`, and `sounds_like`.
        let root_untyped_colleague = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            root_untyped_colleague.path(),
            "kim_owner",
            &json!({
                "id": "kim_owner",
                "name": "김민수",
                "type": "Person",
                "is_principal": true
            }),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root_untyped_colleague.path(),
            "kim_colleague_legacy",
            &json!({
                "id": "kim_colleague_legacy",
                "name": "김민수 과장"
            }),
            None,
        )
        .unwrap();
        let owner_untyped = JournalOwner::load(root_untyped_colleague.path()).unwrap();
        assert_eq!(owner_untyped.actor("김민수"), NamedActor::Owner);
        assert_eq!(owner_untyped.actor("김민수님"), NamedActor::Other);
        assert_eq!(owner_untyped.canonical_polite_form("김민수님"), None);
        assert!(!owner_untyped.sounds_like("김민수님"));

        // Symmetric Japanese-titled colleague guard on Latin multi-word owner.
        let root_en_ja_guard = tempfile::tempdir().unwrap();
        fs::create_dir_all(root_en_ja_guard.path().join("config")).unwrap();
        fs::write(
            root_en_ja_guard.path().join("config/journal.json"),
            json!({"identity": {"name": "Alice Smith"}}).to_string(),
        )
        .unwrap();
        let owner_en_ja_plain = JournalOwner::load(root_en_ja_guard.path()).unwrap();
        assert_eq!(owner_en_ja_plain.actor("Alice님"), NamedActor::Other);
        assert_eq!(owner_en_ja_plain.actor("Aliceさん"), NamedActor::Other);
        assert!(
            !owner_en_ja_plain.sounds_like("Alice님"),
            "derived given-name polite form must not match owner via sounds_like"
        );
        assert!(
            !owner_en_ja_plain.sounds_like("Aliceさん"),
            "derived given-name Japanese polite form must not match owner via sounds_like"
        );
        assert!(!owner_en_ja_plain.sounds_like("Alice Smith 과장"));
        assert!(!owner_en_ja_plain.sounds_like("Alice Smith 部長"));
        assert!(!owner_en_ja_plain.sounds_like("Alice Smith 営業部長"));
        solstone_core_entity::save_entity_identity(
            root_en_ja_guard.path(),
            "alice_smith_ja_dept",
            &json!({
                "id": "alice_smith_ja_dept",
                "name": "Alice Smith 営業部長",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        let owner_en_ja_guarded = JournalOwner::load(root_en_ja_guard.path()).unwrap();
        assert_eq!(
            owner_en_ja_guarded.actor("Alice Smithさん"),
            NamedActor::Other
        );
        assert!(
            !owner_en_ja_guarded.sounds_like("Alice Smithさん"),
            "Japanese-titled colleague must block Latin owner polite match in both actor and sounds_like"
        );

        // Multi-word owner with bare Korean title colleague ("Alice Smith 과장",
        // "김 민수 과장"): blocks both polite actor and sounds_like.
        let root_bare_ko = tempfile::tempdir().unwrap();
        fs::create_dir_all(root_bare_ko.path().join("config")).unwrap();
        fs::write(
            root_bare_ko.path().join("config/journal.json"),
            json!({"identity": {"name": "Alice Smith"}}).to_string(),
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root_bare_ko.path(),
            "alice_smith_ko_bare",
            &json!({
                "id": "alice_smith_ko_bare",
                "name": "Alice Smith 과장",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        let owner_bare_ko = JournalOwner::load(root_bare_ko.path()).unwrap();
        assert_eq!(owner_bare_ko.actor("Alice Smith님"), NamedActor::Other);
        assert!(!owner_bare_ko.sounds_like("Alice Smith님"));
        assert!(!owner_bare_ko.sounds_like("Alice Smith 과장"));

        let root_ko_spaced = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            root_ko_spaced.path(),
            "gim_min_su_spaced",
            &json!({
                "id": "gim_min_su_spaced",
                "name": "김 민수",
                "type": "Person",
                "is_principal": true
            }),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root_ko_spaced.path(),
            "gim_min_su_spaced_gwajang",
            &json!({
                "id": "gim_min_su_spaced_gwajang",
                "name": "김 민수 과장",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        let owner_ko_spaced = JournalOwner::load(root_ko_spaced.path()).unwrap();
        assert_eq!(owner_ko_spaced.actor("김 민수님"), NamedActor::Other);
        assert!(!owner_ko_spaced.sounds_like("김 민수님"));
        assert!(!owner_ko_spaced.sounds_like("김 민수 과장"));

        // Configured polite owner form ("渡辺さん"): canonical_polite_form resolves
        // bare ("渡辺") and alternate polite ("渡辺様") detections symmetrically with actor.
        let root_polite_cfg = tempfile::tempdir().unwrap();
        fs::create_dir_all(root_polite_cfg.path().join("config")).unwrap();
        fs::write(
            root_polite_cfg.path().join("config/journal.json"),
            json!({"identity": {"name": "渡辺さん"}}).to_string(),
        )
        .unwrap();
        let owner_polite_cfg = JournalOwner::load(root_polite_cfg.path()).unwrap();
        assert_eq!(owner_polite_cfg.actor("渡辺"), NamedActor::Owner);
        assert_eq!(owner_polite_cfg.actor("渡辺様"), NamedActor::Owner);
        assert_eq!(
            owner_polite_cfg.canonical_polite_form("渡辺"),
            Some("渡辺さん")
        );
        assert_eq!(
            owner_polite_cfg.canonical_polite_form("渡辺様"),
            Some("渡辺さん")
        );
    }

    #[test]
    fn experience_compose_retry_in_generate_and_write_rejects_empty_and_missing_moments_json() {
        use std::collections::{BTreeMap, BTreeSet};

        for bad_retry in [
            "{}",
            r#"{"title":"Morning walk","summary":"Alex walked around the park."}"#,
            r#"{"title":"Morning walk","summary":"Alex walked around the park.","moments":null}"#,
        ] {
            let root = tempfile::tempdir().unwrap();
            let journal = root.path();
            solstone_core_facets::create_facet(journal, "personal", "Personal", "", "", "", None)
                .unwrap();
            let exp_id = "exp_20261214_retrytest";
            let exp_dir = journal.join("facets/personal/experiences");
            fs::create_dir_all(&exp_dir).unwrap();
            let exp_row = json!({
                "id": exp_id,
                "primary_facet": "personal",
                "anchor_day": "20261214",
                "started_at": "2026-12-14T09:00:00Z",
                "ended_at": "2026-12-14T09:30:00Z",
                "title": "Draft",
                "category": "outing"
            });
            fs::write(exp_dir.join("20261214.jsonl"), format!("{exp_row}\n")).unwrap();

            let packet = crate::experiences::ComposePacket {
                experience_id: exp_id.to_owned(),
                primary_facet: "personal".to_owned(),
                anchor_day: "20261214".to_owned(),
                owner: crate::experiences::OwnerIdentity {
                    full_name: "Alex Rivera".to_owned(),
                    preferred: "Alex".to_owned(),
                    entity_id: "owner".to_owned(),
                    aliases: vec!["alex".to_owned()],
                },
                act_entries: vec![],
                valid_act_handles: BTreeMap::new(),
                valid_seg_refs: BTreeSet::new(),
                valid_media_refs: BTreeSet::new(),
                corroborated_people: vec![],
                person_activity_handles: BTreeMap::new(),
                grounding_corpus: String::new(),
                prompt_text: String::new(),
                output_language: None,
                rewrite: Default::default(),
            };
            let state =
                PrePostState::ExperienceCompose(Box::new(crate::experiences::ComposePreState {
                    loaded: solstone_core_facets::get_experience(
                        journal, "personal", "20261214", exp_id,
                    )
                    .unwrap()
                    .unwrap(),
                    packet,
                }));
            let mut prepared = PreparedTalent::new(
                "experience_compose".to_owned(),
                json!({
                    "prompt": "Compose JSON.",
                    "max_output_tokens": 1024,
                    "day": "20261214",
                    "facet": "personal",
                    "experience_id": exp_id
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let context = ExecutionContext {
                journal: journal.to_path_buf(),
            };
            // Pass 1 is valid with moments: [] and a 1st-person violation triggering retry.
            let pass_1 = r#"{"title":"Morning walk","summary":"I walked around the park.","moments":[],"locations":[]}"#;
            let call_idx = AtomicUsize::new(0);
            let executor = |_: &GenerateRequest| {
                let text = if call_idx.fetch_add(1, Ordering::SeqCst) == 0 {
                    pass_1
                } else {
                    bad_retry
                };
                Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                    id: None,
                    text: text.to_owned(),
                    model: "test-model".into(),
                    finish_reason: "stop".into(),
                    usage: json!({}),
                    thinking: None,
                    schema_validation: None,
                    input_budget: None,
                    request_budget: None,
                    inference: None,
                    hints_applied: vec![],
                })))
            };
            let outcome = generate_and_write(
                &mut prepared,
                &context,
                &executor,
                &mut Vec::new(),
                Some((
                    contract::resolve_hook("experience_compose").expect("compose hook"),
                    state,
                )),
                &solstone_core_generate::Cancellation::never(),
            );
            assert_eq!(call_idx.load(Ordering::SeqCst), 2, "bad_retry={bad_retry}");
            assert!(
                matches!(outcome, RuntimeOutcome::Finished { .. }),
                "malformed retry must not overwrite valid pass 1 (bad_retry={bad_retry}): {outcome:?}"
            );
        }
    }
}
