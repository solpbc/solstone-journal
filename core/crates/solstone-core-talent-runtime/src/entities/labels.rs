// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Labels the journal writes, after an ordinary completed day.
//!
//! An entity never tried before is asked about once: one saved that day, one
//! made any other way, and, the first time this runs, every entity the journal
//! already has. After that an entity is asked about again on a day it comes up,
//! and a different label waits until a second day gives the same one. A label
//! the owner wrote is never asked about or replaced.
//!
//! One small call runs at a time, behind every other kind of work, and no lock
//! is held during it. No other thinking starts while a day's run goes on, so a
//! run ends after [`RUN_LIMIT_MS`] and the next day's carries on from there.
//! Nothing from a day the owner hid is sent, and when the hidden days can't be
//! read nothing is sent at all. The same goes for a name the owner hid in a facet
//! or took out of it, and for a facet where that can't be read.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use jiff::{Span, Timestamp, civil::Date};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_entity::hidden_names::{HiddenKeys, facet_hidden_keys};
use solstone_core_entity::{entity_is_hidden, entity_label, identity_is_principal};
use solstone_core_entity_matching::{
    NameOf, PoliteGuards, entity_type_is_person, honorific_titles_conflict,
    normalize_resolution_query, polite_base_normalized, types_apart,
};
use solstone_core_format::content::body_hidden_days::read_hidden_days;
use solstone_core_generate::{Cancellation, ContentPart, GenerateRequest, GenerateResponse};
use solstone_core_generate_wire::{GenerateCallContext, respond_with_context};
use solstone_core_journal_config::work_priority::{WorkBand, WorkPriority};
use solstone_core_local::LocalInferenceAuthority;
use solstone_core_system::processing::processing_allowed;
use solstone_core_system::work_policy::WorkPolicy;

use crate::facet_description::{Checkpoint, HostedGenerate};

const CONTEXT: &str = "entity_label";
const PROMPT: &str = "You are given one entry from a private journal: someone or something in the journal owner's life, with what the journal has saved about it. Give it a label: the everyday word its owner would say when someone asks who or what it is.

For a person, the label is what they do or what they are known for, or what they are to the owner when the notes say it outright.

For an animal, a character or an AI agent, the label is which kind of being it is. For a group, it is what kind of group it is. For anything else, it is what kind of thing it is.

Write one word, lowercase and singular, that people say out loud.

The entry's type is already known, so the label always says something more exact than the type does.

An empty label is a good answer, and the right one whenever the notes only show the entry taking part in something without saying who or what it is.

First write `shown`: the words in the notes that say who or what it is, copied, or empty when no words do. Then `relation_to`: `owner` when those words name a relationship to the journal's owner (family, friendship, romance, work), `someone else` when the relationship they name is to anyone else, and `none` when they name no relationship. Then write `label` from those words: when `relation_to` is `someone else`, leave the relationship out, and leave the label empty if nothing else says who they are.";

/// Added when the journal writes in another language, whose own instruction
/// covers prose and leaves a label copied from English notes in English.
const LANGUAGE: &str = "Write `label` in the language you are told to write prose in, even when the notes are in another language.";

/// How many of an entity's latest days one call reads, one note from each.
const NOTE_DAYS: usize = 5;
const NOTE_CHARS: usize = 300;
const DESCRIPTIONS: usize = 2;
const DESCRIPTION_CHARS: usize = 400;
const OTHER_NAMES: usize = 4;
/// Calls between saves of what was tried. A run stopped before a save asks
/// about at most this many entities again.
const SAVE_EVERY: usize = 25;
/// Failed calls in a row that end a run, for the next day's to pick up.
const FAILURES_IN_A_ROW: usize = 5;
/// How long one run may go on.
const RUN_LIMIT_MS: i64 = 10 * 60 * 1000;

/// What was tried, by entity. Losing it costs at most one more call for each
/// entity that has no label.
const TRIED_FILE: &str = "health/entity-labels.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Tried {
    /// The last day whose notes were read.
    day: String,
    /// A label that day gave in place of the entity's own, waiting for a
    /// second day to give it too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    waiting: Option<String>,
}

type TriedEntities = BTreeMap<String, Tried>;

struct Entry {
    id: String,
    folder: String,
    /// As it was when the run began.
    identity: Value,
    /// `(facet, text)`.
    descriptions: Vec<(String, String)>,
    /// Latest first, at most one a day.
    notes: Vec<Note>,
}

/// What a day says of an entity, and the name it says it under.
struct Note {
    facet: String,
    day: String,
    name: String,
    kind: Option<String>,
    text: String,
}

/// What the owner hid in one facet, or took out of it.
struct SetAside {
    hidden: HiddenKeys,
    detached: BTreeSet<String>,
}

impl SetAside {
    /// `None` when it can't be read, since anything in the facet may be hidden.
    fn read(root: &Path, facet: &str) -> Option<Self> {
        let read = || -> Result<Self, String> {
            let hidden = facet_hidden_keys(root, facet).map_err(|error| error.to_string())?;
            let (detached, attached): (Vec<_>, Vec<_>) =
                solstone_core_facets::list_scoped_facet_entities_tolerant(root, facet, true, true)
                    .map_err(|error| error.to_string())?
                    .into_iter()
                    .partition(|link| link.detached);
            let attached: BTreeSet<String> =
                attached.into_iter().map(|link| link.entity_id).collect();
            Ok(Self {
                hidden,
                detached: detached
                    .into_iter()
                    .map(|link| link.entity_id)
                    .filter(|id| !attached.contains(id))
                    .collect(),
            })
        };
        read()
            .inspect_err(|error| {
                log::warn!("entity labels: what is hidden in {facet} can't be read: {error}");
            })
            .ok()
    }

    fn holds(&self, id: &str, name: &str, kind: Option<&str>) -> bool {
        self.detached.contains(id) || self.hidden.is_hidden_typed(name, kind)
    }
}

#[derive(Deserialize)]
struct Answer {
    label: String,
}

/// What a run reads once, before the first call.
#[derive(Default)]
struct Due {
    /// In the order they are asked about.
    entries: Vec<Entry>,
    /// The ids of the entities that came up that day.
    came_up: BTreeSet<String>,
    /// The facets whose words the entries hold.
    facets: Vec<String>,
}

/// What one run did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Outcome {
    calls: usize,
    written: usize,
    failed: usize,
}

/// The parts of a run the journal decides while it goes.
struct Run<'a> {
    now_ms: &'a dyn Fn() -> i64,
    stop: &'a dyn Fn() -> bool,
    /// Whether work of this kind may call a model now.
    admits: &'a dyn Fn(WorkBand) -> bool,
    ask: &'a dyn Fn(&GenerateRequest) -> Option<String>,
}

/// Label what `day` left without one, once it is complete and was yesterday.
pub fn after_daily(
    root: &Path,
    day: &str,
    now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
    cancelled: Checkpoint,
    executor: Option<&HostedGenerate>,
    acquire: impl Fn(&Path) -> Option<LocalInferenceAuthority>,
) {
    let zone = solstone_core_journal_config::owner_zone(root);
    let clock = now_ms.clone();
    let today = move || {
        Timestamp::from_millisecond(clock())
            .ok()
            .map(|now| now.to_zoned_datetime(zone.clone()).date())
    };
    let Some(started) = today().filter(|today| is_yesterday(day, *today)) else {
        return;
    };
    let stop: Checkpoint = Arc::new(move || cancelled() || today() != Some(started));
    let ask = |request: &GenerateRequest| ask(root, request, &stop, executor, &acquire);
    let outcome = tend(
        root,
        day,
        &Run {
            now_ms: now_ms.as_ref(),
            stop: stop.as_ref(),
            admits: &|band| may_run(root, band),
            ask: &ask,
        },
    );
    if outcome.calls > 0 {
        log::info!(
            "entity labels: {} asked, {} written, {} failed",
            outcome.calls,
            outcome.written,
            outcome.failed
        );
    }
}

/// One call on this journal's own settings, behind every other kind of work
/// whatever this process runs at. It ends when `stop` does.
fn ask(
    root: &Path,
    request: &GenerateRequest,
    stop: &Checkpoint,
    executor: Option<&HostedGenerate>,
    acquire: &impl Fn(&Path) -> Option<LocalInferenceAuthority>,
) -> Option<String> {
    let response = match executor {
        Some(host) => host(request, stop.clone()).ok()?,
        None => respond_with_context(
            request,
            &Default::default(),
            root,
            acquire,
            &GenerateCallContext {
                priority: WorkPriority {
                    band: WorkBand::Remake,
                    source_time: 0,
                },
                cancellation: &Cancellation::from_fn(stop.as_ref()),
            },
        )
        .ok()?,
    };
    match response {
        GenerateResponse::Generated(generated)
            if !stop()
                && generated
                    .schema_validation
                    .as_ref()
                    .is_none_or(|checked| checked["valid"] != false) =>
        {
            Some(generated.text)
        }
        _ => None,
    }
}

fn is_yesterday(day: &str, today: Date) -> bool {
    today
        .checked_sub(Span::new().days(1))
        .is_ok_and(|date| solstone_core_time::day_key(date) == day)
}

fn may_run(root: &Path, band: WorkBand) -> bool {
    processing_allowed(root) && WorkPolicy::read(root).is_ok_and(|policy| policy.permits(band))
}

fn tend(root: &Path, day: &str, run: &Run<'_>) -> Outcome {
    let mut outcome = Outcome::default();
    let started = (run.now_ms)();
    let mut tried = read_tried(root);
    let due = match due_entries(root, day, &mut tried) {
        Ok(found) => found,
        Err(error) => {
            log::warn!("entity labels: nothing asked: {error}");
            return outcome;
        }
    };
    let in_english = solstone_core_journal_config::read_output_language(root).is_none();
    let mut unsaved = 0;
    let mut failures = 0;
    for mut entry in due.entries {
        // An entity that didn't come up that day is older history, which an
        // owner paying for each call has to agree to first.
        let band = if due.came_up.contains(&entry.id) {
            WorkBand::Recent
        } else {
            WorkBand::Remake
        };
        if (run.stop)() || !(run.admits)(band) || (run.now_ms)() - started >= RUN_LIMIT_MS {
            break;
        }
        // A facet muted or added since the run began changes what every later
        // entry may say, so the next day's run reads them all again.
        match enabled_facets(root) {
            Ok(facets) if facets == due.facets => {}
            Ok(_) => break,
            Err(error) => {
                log::warn!("entity labels: nothing more asked: {error}");
                break;
            }
        }
        if changed_since(root, &entry) {
            continue;
        }
        let hidden = read_hidden_days(root);
        if hidden.days().is_none() {
            log::warn!("entity labels: hidden days can't be read, nothing more asked");
            break;
        }
        entry
            .notes
            .retain(|note| hidden.hides(&note.day) == Some(false));
        drop_set_aside(root, &mut entry);
        if entry.notes.is_empty() && entry.descriptions.is_empty() {
            continue;
        }
        outcome.calls += 1;
        let Some(answer) = (run.ask)(&request(&entry, in_english))
            .and_then(|text| serde_json::from_str::<Answer>(&text).ok())
        else {
            outcome.failed += 1;
            failures += 1;
            if failures == FAILURES_IN_A_ROW {
                break;
            }
            continue;
        };
        failures = 0;
        // Changed while the model was answering: the answer, even an empty one,
        // is about something else, and the entity is asked about again.
        if changed_since(root, &entry) {
            continue;
        }
        let current = entity_label(&entry.identity).map(|label| label.text);
        let new = solstone_core_entity::journal_label_text(&entry.identity, &answer.label);
        let (next, write) = settle(
            tried.get(&entry.id),
            current.as_deref(),
            new.as_deref(),
            day,
        );
        if let Some(text) = new.filter(|_| write) {
            match solstone_core_entity::write_journal_label(
                root,
                &entry.id,
                &entry.identity,
                &text,
                (run.now_ms)(),
            ) {
                Ok(true) => outcome.written += 1,
                Ok(false) => continue,
                Err(error) => {
                    log::warn!("entity labels: a label wasn't saved: {error}");
                    outcome.failed += 1;
                    continue;
                }
            }
        }
        tried.insert(entry.id, next);
        unsaved += 1;
        if unsaved == SAVE_EVERY {
            save_tried(root, &tried);
            unsaved = 0;
        }
    }
    if unsaved > 0 {
        save_tried(root, &tried);
    }
    outcome
}

/// Whether to write `new`, and what to remember. The first answer for an
/// entity without a label is written at once. Any later one that differs waits
/// for a second day, and an empty answer changes nothing.
fn settle(
    before: Option<&Tried>,
    current: Option<&str>,
    new: Option<&str>,
    day: &str,
) -> (Tried, bool) {
    let mut next = Tried {
        day: day.to_owned(),
        waiting: None,
    };
    let Some(new) = new.filter(|new| Some(*new) != current) else {
        return (next, false);
    };
    let first = before.is_none() && current.is_none();
    let again = before.and_then(|tried| tried.waiting.as_deref()) == Some(new);
    if first || again {
        return (next, true);
    }
    next.waiting = Some(new.to_owned());
    (next, false)
}

/// Whether the journal may put its own label on this entity.
fn may_label(identity: &Value) -> bool {
    !entity_is_hidden(identity)
        && !identity_is_principal(identity)
        && !entity_label(identity).is_some_and(|label| label.set_by_owner)
}

/// Whether an entity is no longer the one the run read. Its notes were matched
/// by the names it had then, so a new name waits for the next day's run.
fn changed_since(root: &Path, entry: &Entry) -> bool {
    let Ok(Some(now)) = solstone_core_entity::read_entity_identity(root, &entry.folder) else {
        return true;
    };
    now.entity_id() != entry.id
        || !may_label(now.value())
        || ["name", "aka", "type", "label"]
            .iter()
            .any(|field| now.value().get(*field) != entry.identity.get(*field))
}

/// Leave out what the owner hid, or took out of a facet, since the run read it.
fn drop_set_aside(root: &Path, entry: &mut Entry) {
    let Entry {
        id,
        identity,
        descriptions,
        notes,
        ..
    } = entry;
    let mut aside: BTreeMap<String, Option<SetAside>> = BTreeMap::new();
    let mut shown = |facet: &str, name: &str, kind: Option<&str>| {
        aside
            .entry(facet.to_owned())
            .or_insert_with(|| SetAside::read(root, facet))
            .as_ref()
            .is_some_and(|aside| !aside.holds(id, name, kind))
    };
    notes.retain(|note| shown(&note.facet, &note.name, note.kind.as_deref()));
    let (name, kind) = (text_of(identity, "name"), text_of(identity, "type"));
    descriptions.retain(|(facet, _)| shown(facet, name.unwrap_or_default(), kind));
}

/// The facets the owner hasn't muted. A muted one is set aside, and so is what
/// it says.
fn enabled_facets(root: &Path) -> Result<Vec<String>, String> {
    solstone_core_facets::observe_declared_facet_inventory(root)
        .map(|inventory| inventory.enabled)
        .map_err(|error| error.to_string())
}

/// The entities to ask about, with their saved descriptions and latest notes:
/// those that came up on `day`, then the ones noted most recently. One never
/// asked about goes before one asked about again, or a day with more of them
/// than a run has time for would keep the same ones waiting. Drops from `tried`
/// the entities the journal no longer has.
fn due_entries(root: &Path, day: &str, tried: &mut TriedEntities) -> Result<Due, String> {
    let mut entries: Vec<Entry> = solstone_core_entity::live_journal_entities(root)
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(|(folder, entity)| Entry {
            id: entity.id,
            folder,
            identity: entity.value,
            descriptions: Vec::new(),
            notes: Vec::new(),
        })
        .collect();
    let live: BTreeSet<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
    tried.retain(|id, _| live.contains(id.as_str()));
    let guards =
        solstone_core_entity::load_journal_polite_guards(root).map_err(|e| e.to_string())?;
    let names = Names::of(&entries, guards);

    let facets = enabled_facets(root)?;
    // What a facet holds is read only where what is hidden there can be.
    let readable: Vec<(&String, SetAside)> = facets
        .iter()
        .filter_map(|facet| Some((facet, SetAside::read(root, facet)?)))
        .collect();
    let named_by = |entries: &[Entry], aside: &SetAside, row: &Value| {
        let name = text_of(row, "name")?;
        names
            .holder(entries, row)
            .filter(|at| !aside.holds(&entries[*at].id, name, text_of(row, "type")))
    };
    let hidden = read_hidden_days(root);
    let mut came_up = BTreeSet::new();
    if hidden.hides(day) == Some(false) {
        for (facet, aside) in &readable {
            for row in detections(root, facet, day)? {
                came_up.extend(named_by(&entries, aside, &row));
            }
        }
    }
    let due: BTreeSet<usize> = (0..entries.len())
        .filter(|at| {
            let entry = &entries[*at];
            if !may_label(&entry.identity) {
                return false;
            }
            match tried.get(&entry.id) {
                None if entity_label(&entry.identity).is_none() => true,
                before => {
                    came_up.contains(at) && before.is_none_or(|tried| tried.day.as_str() < day)
                }
            }
        })
        .collect();
    if due.is_empty() {
        return Ok(Due::default());
    }

    let by_id: BTreeMap<String, usize> = due
        .iter()
        .map(|at| (entries[*at].id.clone(), *at))
        .collect();
    let mut days: Vec<(String, usize)> = Vec::new();
    for (index, (facet, aside)) in readable.iter().enumerate() {
        for link in
            solstone_core_facets::list_scoped_facet_entities_tolerant(root, facet, false, false)
                .map_err(|error| error.to_string())?
        {
            let Some(at) = by_id.get(&link.entity_id) else {
                continue;
            };
            let entry = &mut entries[*at];
            let name = text_of(&entry.identity, "name").unwrap_or_default();
            if aside.holds(&entry.id, name, text_of(&entry.identity, "type")) {
                continue;
            }
            let text = one_line(&link.relationship, "description", DESCRIPTION_CHARS);
            let descriptions = &mut entry.descriptions;
            if descriptions.len() < DESCRIPTIONS
                && let Some(text) =
                    text.filter(|text| descriptions.iter().all(|(_, saved)| saved != text))
            {
                descriptions.push(((*facet).clone(), text));
            }
        }
        for found in solstone_core_facets::detected_days(root, facet).map_err(|e| e.to_string())? {
            if found.as_str() <= day {
                days.push((found, index));
            }
        }
    }
    days.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut short: BTreeSet<usize> = due.clone();
    for (found, index) in days {
        if short.is_empty() {
            break;
        }
        if hidden.hides(&found) != Some(false) {
            continue;
        }
        let (facet, aside) = &readable[index];
        for row in detections(root, facet, &found)? {
            let Some(at) = named_by(&entries, aside, &row).filter(|at| short.contains(at)) else {
                continue;
            };
            let Some(text) = one_line(&row, "description", NOTE_CHARS) else {
                continue;
            };
            let notes = &mut entries[at].notes;
            if notes.last().is_none_or(|last| last.day != found) {
                notes.push(Note {
                    facet: (*facet).clone(),
                    day: found.clone(),
                    name: text_of(&row, "name").unwrap_or_default().to_owned(),
                    kind: text_of(&row, "type").map(str::to_owned),
                    text,
                });
            }
            if notes.len() == NOTE_DAYS {
                short.remove(&at);
            }
        }
    }
    let ids: BTreeSet<String> = came_up.iter().map(|at| entries[*at].id.clone()).collect();
    let mut picked: Vec<Entry> = entries
        .into_iter()
        .enumerate()
        .filter(|(at, _)| due.contains(at))
        .map(|(_, entry)| entry)
        .collect();
    picked.sort_by_cached_key(|entry| {
        let latest = entry.notes.first().map(|note| note.day.clone());
        (
            !ids.contains(&entry.id),
            tried.contains_key(&entry.id),
            Reverse(latest),
        )
    });
    Ok(Due {
        entries: picked,
        came_up: ids,
        facets,
    })
}

/// Which entity a name belongs to.
struct Names {
    written: BTreeMap<String, Vec<usize>>,
    /// People by name without a polite ending, so 田中さん finds 田中.
    polite: BTreeMap<String, BTreeSet<usize>>,
}

impl Names {
    fn of(entries: &[Entry], guards: PoliteGuards) -> Self {
        let mut names = Self {
            written: BTreeMap::new(),
            polite: BTreeMap::new(),
        };
        for (at, entry) in entries.iter().enumerate() {
            let person = entity_type_is_person(text_of(&entry.identity, "type"));
            let owner = identity_is_principal(&entry.identity);
            for name in written_names(&entry.identity) {
                let name = normalize_resolution_query(name);
                let base = polite_base_normalized(&name);
                if guards.allows_polite_base(person, owner, base) {
                    names.polite.entry(base.to_owned()).or_default().insert(at);
                }
                let holders = names.written.entry(name).or_default();
                if holders.last() != Some(&at) {
                    holders.push(at);
                }
            }
        }
        names
    }

    /// The one person `name` is a polite way of writing, when nobody is written
    /// that way. A title that isn't theirs (田中課長 for 田中部長) is someone else's.
    fn politely(&self, entries: &[Entry], name: &str, kind: Option<&str>) -> Option<usize> {
        if !NameOf::typed(kind).allows_polite() {
            return None;
        }
        let normalized = normalize_resolution_query(name);
        let holders = self.polite.get(polite_base_normalized(&normalized))?;
        let at = holders.first().filter(|_| holders.len() == 1)?;
        written_names(&entries[*at].identity)
            .all(|written| !honorific_titles_conflict(name, written))
            .then_some(*at)
    }

    /// The one entity `row` names. When several share the name, the one of the
    /// row's type, and none when that still leaves more than one. What a row
    /// says of a person is never a place's, nor the other way round.
    fn holder(&self, entries: &[Entry], row: &Value) -> Option<usize> {
        let name = text_of(row, "name")?;
        let kind = |value: &Value| text_of(value, "type").map(str::to_owned);
        let row_kind = kind(row);
        let Some(written) = self.written.get(&normalize_resolution_query(name)) else {
            return self.politely(entries, name, row_kind.as_deref());
        };
        let holders: Vec<usize> = written
            .iter()
            .copied()
            .filter(|at| !types_apart(kind(&entries[*at].identity).as_deref(), row_kind.as_deref()))
            .collect();
        if let [only] = holders.as_slice() {
            return Some(*only);
        }
        let mut same_type = holders
            .into_iter()
            .filter(|at| kind(&entries[*at].identity) == row_kind);
        let first = same_type.next()?;
        same_type.next().is_none().then_some(first)
    }
}

fn text_of<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    value.get(field).and_then(Value::as_str)
}

/// An entity's name and its other names, as written.
fn written_names(identity: &Value) -> impl Iterator<Item = &str> {
    let aka = identity.get("aka").and_then(Value::as_array);
    identity
        .get("name")
        .into_iter()
        .chain(aka.into_iter().flatten())
        .filter_map(Value::as_str)
}

fn detections(root: &Path, facet: &str, day: &str) -> Result<Vec<Value>, String> {
    solstone_core_facets::read_detected_entities(root, facet, day)
        .map_err(|error| error.to_string())
}

fn one_line(value: &Value, field: &str, max_chars: usize) -> Option<String> {
    let text = value.get(field)?.as_str()?;
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!line.is_empty()).then(|| line.chars().take(max_chars).collect())
}

fn packet(entry: &Entry) -> String {
    let field = |name: &str| {
        entry
            .identity
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
    };
    let mut lines = vec![
        format!("### {}", field("name")),
        format!("Type: {}", field("type")),
    ];
    lines.extend(
        entry
            .descriptions
            .iter()
            .map(|(_, text)| format!("Saved description: {text}")),
    );
    let others: Vec<&str> = entry
        .identity
        .get("aka")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .take(OTHER_NAMES)
        .collect();
    if !others.is_empty() {
        lines.push(format!("Also written: {}", others.join(", ")));
    }
    if !entry.notes.is_empty() {
        lines.push("What happened:".to_owned());
        lines.extend(
            entry
                .notes
                .iter()
                .rev()
                .map(|note| format!("- {}: {}", note.day, note.text)),
        );
    }
    lines.join("\n")
}

fn request(entry: &Entry, in_english: bool) -> GenerateRequest {
    let language = if in_english {
        String::new()
    } else {
        format!("\n\n{LANGUAGE}")
    };
    GenerateRequest {
        id: None,
        context: CONTEXT.to_owned(),
        contents: vec![ContentPart::Text {
            text: format!("{PROMPT}{language}\n\n## Entry\n\n{}", packet(entry)),
        }],
        overflow_text: None,
        system_instruction: None,
        temperature: 0.3,
        max_output_tokens: 200,
        timeout_s: Some(90.0),
        json_output: true,
        json_schema: Some(json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["shown", "relation_to", "label"],
            "properties": {
                "shown": {"type": "string", "maxLength": 160},
                "relation_to": {"type": "string", "enum": ["owner", "someone else", "none"]},
                "label": {"type": "string", "maxLength": solstone_core_entity::LABEL_MAX_CHARS},
            },
        })),
        attempt_index: 0,
        exclusive_admission: false,
        transport_retries: Some(0),
    }
}

fn read_tried(root: &Path) -> TriedEntities {
    match fs::read(root.join(TRIED_FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|error| {
            log::warn!("{TRIED_FILE} can't be read, starting it again: {error}");
            TriedEntities::new()
        }),
        Err(_) => TriedEntities::new(),
    }
}

fn save_tried(root: &Path, tried: &TriedEntities) {
    if let Err(error) = solstone_core_journal_io::write_json(
        root.join(TRIED_FILE),
        tried,
        solstone_core_journal_io::JsonWriteOptions::default(),
    ) {
        log::warn!("{TRIED_FILE} wasn't saved: {error}");
    }
}

#[cfg(test)]
#[path = "labels_tests.rs"]
mod tests;
