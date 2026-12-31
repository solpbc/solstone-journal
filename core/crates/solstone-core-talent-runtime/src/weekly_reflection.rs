// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Weekly reflection reads each activity day's briefing directly from
//! `chronicle/<D>/talents/morning_briefing.json`. It does not use the
//! presentation-day helper.
//!
//! `assess_day` classifies a day in this order. A missing day directory
//! (`NotFound`) or a directory whose `iter_segments` holds no segment outside
//! calendar streams is `NothingShared`: absent, not unreadable, and a briefing
//! file does not override the empty-segment case. Any other metadata error, a
//! non-directory, an `iter_segments` error, a briefing read error other
//! than `NotFound`, bad JSON, a non-object, or a missing or non-array
//! `yesterday` is `Unreadable`. Segments exist and the briefing is
//! `NotFound`: `NotReady`. A `yesterday` array stays `NotOnPage`, with
//! candidates when extraction returned any. `Memory` is applied only in
//! `assemble_reflection`, for a day whose candidate is shown.
//!
//! Empty slots call `finish_unavailable("zero_slots")` before prompt
//! override and generate. That writes `selection.status` `none` and emits
//! no `unavailable_selection` use-log event. The other reasons that reach
//! `unavailable_commit` are `schema_exhausted`, `refused:<wire>`,
//! `transport`, and `clipped`; each writes a fallback page and emits the
//! event. Any other stage failure returns `StageFailed` and writes neither
//! file.
//!
//! `write_page` writes `reflections/weekly/<start>.md`, then `<start>.json`.
//! An index failure records `index_warning` and still returns `Ok`.
//!
//! `apply_prompt_override` inserts the packet JSON as `transcript` and
//! removes `prompt`. It does not call `apply_template_vars`, so the packet
//! stays unsubstituted.
//! `said` is built by code, never by the model, from naturally quoted passages
//! in the story body that match the owner's recognized-voice lines.

#[cfg(test)]
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use jiff::Timestamp;
use jiff::civil::Date;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_facets::load_activity_records;
use solstone_core_format::stored_markdown::{Document, Message};
use solstone_core_home::{HomeContext, readers::enabled_facet_names};
use solstone_core_journal_io::iter_segments;
use solstone_core_segment::{is_body_only_dir, owner_deleted};
use solstone_core_transcripts::VoiceNames;

use crate::contract::{CommitPlan, ParsedOutput, PrePostState};
use crate::writers::{WriteIntent, index_warning};
use crate::{ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, stage_error};

#[cfg(test)]
thread_local! {
    static PINNED_STAGE_NOW: Cell<Option<Timestamp>> = const { Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_pinned_stage_now(now: Option<Timestamp>) {
    PINNED_STAGE_NOW.with(|cell| cell.set(now));
}

#[cfg(test)]
fn pinned_or_utc_now() -> Timestamp {
    PINNED_STAGE_NOW
        .with(|cell| cell.get())
        .unwrap_or_else(Timestamp::now)
}

#[cfg(not(test))]
fn pinned_or_utc_now() -> Timestamp {
    Timestamp::now()
}

static PLACEHOLDER_RE: OnceLock<Regex> = OnceLock::new();

fn placeholder_regex() -> &'static Regex {
    PLACEHOLDER_RE.get_or_init(|| {
        let [now, _] = solstone_core_format::talent_display::someone_said_openings();
        Regex::new(&format!(
            r"(?i)\b(?:(?:speaker[ _-]*[0-9]+|unknown speaker|unidentified speaker)\b|{})",
            regex::escape(now),
        ))
        .expect("valid regex")
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub day: String,
    pub position: usize,
    pub text: String,
    pub placeholder: bool,
    pub word_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub slot_id: String,
    pub coordinate: String,
    pub candidates: Vec<Candidate>,
    pub memory_ids: Vec<String>,
    pub placeholder_only: bool,
    pub oversize: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DayClassification {
    NothingShared,
    NotReady,
    NotOnPage,
    Memory,
    Unreadable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayReport {
    pub day: String,
    pub classification: DayClassification,
}

/// Something the owner said, by their recognized voice, on one of the week's days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub speech_file: String,
    pub sentence_id: i64,
    pub day: String,
    pub facet: String,
    pub record_id: String,
    pub quote: String,
}

/// The most `said` entries one day contributes.
const SAID_PER_DAY: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct WeeklyReflectionState {
    pub publication: Publication,
    pub start_day: String,
    pub end_day: String,
    pub today: Date,
    pub generated_at: String,
    pub day_reports: Vec<DayReport>,
    pub slots: Vec<Slot>,
    pub all_candidates: Vec<(String, Candidate)>, // (memory_id, candidate)
    pub said: Vec<Said>,
    /// True when at least one day in the week holds a displayable live
    /// experience. Suppresses `Message::WeekEmpty` in weekly markdown without
    /// duplicating mutable experience prose (which is indexed live under
    /// `facets/` with full hide enforcement).
    pub has_experiences: bool,
    /// Set when the week already had a page and every slot keeps that page's
    /// memory: the page is remade with this selection and no model call.
    pub kept: Option<KeptSelection>,
}

/// The selection a week's existing page recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptSelection {
    pub status: String,
    pub model: Option<String>,
}

/// The reason a remade week whose every slot is kept makes no model call.
pub const ALL_KEPT: &str = "all_kept";

/// The reason a week whose every experience-less slot has only one candidate
/// selects directly in code without calling the model.
pub const SINGLE_CHOICE: &str = "single_choice";

/// One day of a week's existing page: its state, and the key and words of
/// the memory it shows, if any.
struct ExistingDay {
    day: String,
    state: String,
    memory: Option<(String, String)>,
}

/// The inputs that must still agree when the model returns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Publication {
    target: String,
    locale: String,
    repair: BTreeMap<String, u64>,
    silent: bool,
    finish_only: bool,
    sources: BTreeMap<String, String>,
    left_out: BTreeSet<String>,
}

type ExistingPage = (Vec<ExistingDay>, KeptSelection);

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// A retry may fail before its first rename. Record the pair at admission
// as well as the intended pair so either Markdown file remains identifiable.
#[derive(Serialize, Deserialize)]
struct PublicationMarker {
    markdown: String,
    document: String,
    previous_markdown: Option<String>,
    previous_document: Option<String>,
}

impl PublicationMarker {
    fn read(journal: &Path, start: &str) -> Option<Self> {
        let bytes = fs::read(solstone_core_journal_io::week_publication_path(
            journal, start,
        ))
        .ok()?;
        serde_json::from_slice(&bytes).ok()
    }
    fn recovery(&self, markdown: Option<&String>, document: Option<&String>) -> Option<Recovery> {
        if markdown == Some(&self.markdown) && document == Some(&self.document) {
            Some(Recovery::Finish)
        } else if document == self.previous_document.as_ref()
            && (markdown == Some(&self.markdown) || markdown == self.previous_markdown.as_ref())
        {
            Some(Recovery::Resume)
        } else {
            None
        }
    }
}

enum Recovery {
    Finish,
    Resume,
}

fn finish_publication(journal: &Path, start: &str) -> std::io::Result<()> {
    fs::remove_file(solstone_core_journal_io::week_publication_path(
        journal, start,
    ))?;
    let md_path = journal
        .join("reflections/weekly")
        .join(format!("{start}.md"));
    if let Err(error) = solstone_core_indexer_store::todo::enqueue_path(journal, &md_path) {
        index_warning(&format!(
            "weekly reflection search update could not be queued: {error}"
        ));
    }
    Ok(())
}

fn inspect_week(
    journal: &Path,
    start: Date,
    today: Date,
    target: &str,
    locale: &str,
) -> Result<(Publication, Option<ExistingPage>), String> {
    use solstone_core_cli_copy::{display_for, render_for};
    use solstone_core_format::content::week_left_out::{self, LeftOut};
    use solstone_core_home::weekly::{self, WeekJudgment};
    use solstone_core_system::owner_ask;
    let day = solstone_core_time::day_key(start);
    let unreadable = || {
        display_for(
            locale,
            "journal.cli.talent.hook.week.unreadable",
            [("day", &day)],
        )
    };
    let end = start
        .checked_add(jiff::Span::new().days(6))
        .map_err(|_| unreadable())?;
    if end >= today {
        return Err(display_for(
            locale,
            "journal.cli.talent.hook.week.incomplete",
            [("end", &end), ("today", &today)],
        ));
    }
    let first = solstone_core_journal_config::read_owner_week_start(journal).map_err(|error| {
        display_for(
            locale,
            "journal.cli.talent.compose.settings",
            [("detail", &error)],
        )
    })?;
    let mut plan = Publication {
        target: target.to_owned(),
        locale: locale.to_owned(),
        ..Publication::default()
    };
    if target == "repair" {
        plan.repair = owner_ask::pending_week_days(journal, &day)?;
        if plan.repair.is_empty() {
            return Err(render_for(
                locale,
                "journal.cli.talent.hook.week.repair",
                &[],
            ));
        }
    } else if start.weekday() != first {
        let aligned = solstone_core_time::day_key(solstone_core_time::week_start(start, first));
        return Err(display_for(
            locale,
            "journal.cli.talent.hook.week.start",
            [("day", &day), ("start", &aligned)],
        ));
    }
    let waiting = || display_for(locale, "journal.cli.talent.hook.week.wait", [("day", &day)]);
    let dir = journal.join("reflections/weekly");
    let marked = solstone_core_journal_io::week_publication_pending(journal, &day);
    let exact = weekly::judge_page(journal, &day).map_err(|_| unreadable())?;
    let interrupted =
        matches!(exact, WeekJudgment::CantShow) && marked && can_resume_week(journal, &day);
    let saved = matches!(exact, WeekJudgment::Page(_));
    if target == "repair" && !saved && !interrupted {
        return Err(unreadable());
    }
    // A new interval must never certify a pending correction as built
    // just because the copy's generation time is newer than the request.
    let end_day = solstone_core_time::day_key(end);
    for ask in owner_ask::read(journal)?.values() {
        if ask.week.ended.is_none()
            && ask.day >= day
            && ask.day <= end_day
            && (ask.from_trash() || !saved || target == "scheduled")
            && (!ask.week_requested(&day)
                || !plan.repair.contains_key(&ask.day)
                || (ask.thaw && !ask.thaw_done))
        {
            return Err(waiting());
        }
    }
    plan.silent = target == "repair";
    plan.left_out = match week_left_out::read_left_out(journal) {
        LeftOut::None => BTreeSet::new(),
        LeftOut::Keys(keys) => keys,
        _ => return Err(waiting()),
    };
    let md = dir.join(format!("{day}.md"));
    if solstone_core_journal_io::path_lexists(&md).map_err(|_| unreadable())? {
        if !fs::symlink_metadata(&md).is_ok_and(|meta| meta.is_file()) {
            return Err(unreadable());
        }
        let bytes = fs::read_to_string(&md).map_err(|_| unreadable())?;
        plan.sources
            .insert("markdown".into(), digest(bytes.as_bytes()));
    }
    let page = match exact {
        WeekJudgment::Page(page) => WeekJudgment::Page(page),
        WeekJudgment::Absent => weekly::calendar_week(journal, start),
        WeekJudgment::CantShow if interrupted => {
            weekly::calendar_week_without_exact(journal, start)
        }
        _ => return Err(unreadable()),
    };
    let page = match page {
        WeekJudgment::Absent => return Ok((plan, None)),
        WeekJudgment::Page(page) if page.unavailable_days.is_empty() => page,
        _ => return Err(unreadable()),
    };

    let mut selection = None;
    for source in page
        .days
        .iter()
        .map(|d| &d.page_start)
        .collect::<BTreeSet<_>>()
    {
        if source != &day && solstone_core_journal_io::week_publication_pending(journal, source) {
            return Err(waiting());
        }
        let bytes = fs::read(dir.join(format!("{source}.json"))).map_err(|_| unreadable())?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| unreadable())?;
        plan.sources.insert(source.clone(), digest(&bytes));
        plan.silent |= source != &day || value["silent"] == true;
        let current = KeptSelection {
            status: value["selection"]["status"]
                .as_str()
                .unwrap_or("direct")
                .to_owned(),
            model: value["selection"]["model"].as_str().map(str::to_owned),
        };
        if selection
            .as_ref()
            .is_some_and(|previous| previous != &current)
        {
            selection = Some(KeptSelection {
                status: "direct".into(),
                model: None,
            });
        } else {
            selection = Some(current);
        }
    }
    if saved && marked {
        let marker = PublicationMarker::read(journal, &day).ok_or_else(unreadable)?;
        // Recover through the normal talent completion so Cortex records
        // the finish for live notifications and the next startup scan.
        match marker.recovery(plan.sources.get("markdown"), plan.sources.get(&day)) {
            Some(Recovery::Finish) => {
                plan.finish_only = true;
                return Ok((plan, None));
            }
            Some(Recovery::Resume) => {}
            None => return Err(unreadable()),
        }
    }
    if target == "scheduled" && page.days.len() == 7 && (saved || !marked) {
        return Err(waiting());
    }
    let kept = selection.ok_or_else(unreadable)?;
    let days = page
        .days
        .iter()
        .map(|day| ExistingDay {
            day: day.day.clone(),
            state: day.state.clone(),
            memory: day
                .memory_id
                .as_deref()
                .and_then(|id| page.memories.iter().find(|memory| memory.id == id))
                .map(|memory| (memory.key.clone(), memory.text.clone())),
        })
        .collect();
    Ok((plan, Some((days, kept))))
}

/// The days of a week the owner's open corrections ask to re-make. `None`
/// when no correction asks for it: then every day is weighed as it stands.
fn asked_days(journal: &Path, start_day: &str, end_day: &str) -> Option<BTreeSet<String>> {
    let asks = solstone_core_system::owner_ask::read(journal).ok()?;
    let days = asks
        .values()
        .filter(|ask| ask.week.ended.is_none())
        .filter(|ask| ask.day.as_str() >= start_day && ask.day.as_str() <= end_day)
        .map(|ask| ask.day.clone())
        .collect::<BTreeSet<_>>();
    (!days.is_empty()).then_some(days)
}

/// The candidate that is a changed day's shown memory told again: the one
/// that clearly shares the most words with it. A correction rewrites the
/// day's briefing, and its memory should come back corrected, not as another.
/// Two bullets that share most of their words tell one event twice, as the
/// briefing does for each copy of a stretch: a tie between them is no doubt.
fn successor<'a>(shown: &str, candidates: &'a [Candidate]) -> Option<&'a Candidate> {
    let words = candidates
        .iter()
        .map(|candidate| solstone_core_home::weekly::content_words(&candidate.text))
        .collect::<Vec<_>>();
    let texts = words.iter().cloned().enumerate().collect::<Vec<_>>();
    let one_event = |a: &usize, b: &usize| {
        let shared = words[*a].intersection(&words[*b]).count();
        shared * 2 >= words[*a].len().min(words[*b].len()).max(1)
    };
    solstone_core_home::weekly::clearest_match(
        &solstone_core_home::weekly::content_words(shown),
        &texts,
        one_event,
    )
    .map(|at| &candidates[*at])
}

/// A marker alone cannot authorize replacing an original. Use the same
/// receipt check at discovery, queue preflight and publication.
pub fn can_resume_week(journal: &Path, start: &str) -> bool {
    use solstone_core_home::weekly::{self, WeekJudgment};
    let has_json = match weekly::judge_page(journal, start) {
        Ok(WeekJudgment::Page(_)) => true,
        Ok(WeekJudgment::CantShow) => false,
        _ => return false,
    };
    let Some(marker) = PublicationMarker::read(journal, start) else {
        return false;
    };
    let dir = journal.join("reflections/weekly");
    let hash = |suffix: &str| -> std::io::Result<Option<String>> {
        let path = dir.join(format!("{start}.{suffix}"));
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => Ok(Some(digest(&fs::read(path)?))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            _ => Err(std::io::ErrorKind::InvalidData.into()),
        }
    };
    let (Ok(md), Ok(json)) = (hash("md"), hash("json")) else {
        return false;
    };
    has_json == json.is_some()
        && (has_json || md.is_some())
        && marker.recovery(md.as_ref(), json.as_ref()).is_some()
}

pub fn build(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
) -> Result<PrePostState, RuntimeOutcome> {
    let utc = pinned_or_utc_now();
    let zoned = utc.to_zoned_datetime(solstone_core_journal_config::owner_zone(&context.journal));
    let today = zoned.date();
    // Milliseconds, so the time a page was built compares exactly with the
    // time an owner asked for it; a whole second prints as before. A wall
    // clock the zone shows twice keeps its full fraction.
    let instant = zoned.timestamp();
    let truncated = jiff::Timestamp::new(
        instant.as_second(),
        instant.subsec_nanosecond() / 1_000_000 * 1_000_000,
    )
    .map_or_else(
        |_| zoned.clone(),
        |at| at.to_zoned_datetime(zoned.time_zone().clone()),
    );
    let generated_at =
        solstone_core_time::zoned_rfc3339(&truncated, solstone_core_time::Precision::AutoSi, true);

    let day_str = configured_day(prepared);
    let start_date = match solstone_core_time::parse_day(&day_str) {
        Some(date) => date,
        None => {
            return Err(RuntimeOutcome::StageFailed(stage_error(
                "build",
                "weekly_reflection",
                prepared,
                solstone_core_cli_copy::display_for(
                    prepared.stage_locale(),
                    "journal.cli.talent.hook.day.invalid",
                    [("day", &(day_str))],
                ),
            )));
        }
    };

    let Ok(end_date) = start_date.checked_add(jiff::Span::new().days(6)) else {
        return Err(RuntimeOutcome::StageFailed(stage_error(
            "build",
            "weekly_reflection",
            prepared,
            solstone_core_cli_copy::display_for(
                prepared.stage_locale(),
                "journal.cli.talent.hook.day.invalid",
                [("day", &(day_str))],
            ),
        )));
    };
    let start_day = solstone_core_time::day_key(start_date);
    let end_day = solstone_core_time::day_key(end_date);

    let mut day_reports = Vec::new();
    let mut slots = Vec::new();
    let mut all_candidates = Vec::new();
    let mut said = Vec::new();
    let mut has_experiences = false;
    let mut slot_counter = 0usize;
    let mut memory_counter = 0usize;
    let facets = enabled_facet_names(&HomeContext::new(&context.journal, utc));
    // Every entity is read to name voices; once for the week, not per record.
    let voices = crate::transcript::voice_names(&context.journal);
    // A remade week keeps each day whose shown memory is still among its
    // candidates at the same day, position and text. A day whose memory
    // changed shows that memory told again, when one candidate clearly is.
    // When the owner's corrections ask for the remake, a day they don't name
    // stays as the page had it; only the days they name are picked again.
    let target = prepared
        .config
        .get("week_target")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (publication, existing) = inspect_week(
        &context.journal,
        start_date,
        today,
        target,
        prepared.stage_locale(),
    )
    .map_err(|detail| {
        RuntimeOutcome::StageFailed(stage_error("build", "weekly_reflection", prepared, detail))
    })?;
    let asked = if !publication.repair.is_empty() {
        Some(publication.repair.keys().cloned().collect())
    } else {
        existing
            .as_ref()
            .and_then(|_| asked_days(&context.journal, &start_day, &end_day))
    };
    let mut kept_slots = 0usize;

    let mut curr = start_date;
    while !publication.finish_only && curr <= end_date {
        let curr_str = solstone_core_time::day_key(curr);
        said.extend(said_on_day(
            &context.journal,
            &facets,
            &curr_str,
            voices.as_ref(),
        ));

        let has_day_experience =
            match solstone_core_facets::load_live_experiences_on_day(&context.journal, &curr_str) {
                Ok(rows) => rows
                    .iter()
                    .any(solstone_core_facets::is_displayable_experience),
                Err(error) => {
                    log::warn!(
                        "weekly_reflection: live experience lookup failed for {curr_str}: {error}"
                    );
                    false
                }
            };

        if has_day_experience {
            has_experiences = true;
            // Experiences lead this day; skip daily-summary slot generation.
            day_reports.push(DayReport {
                day: curr_str,
                classification: DayClassification::NotOnPage,
            });
            let Ok(next) = curr.tomorrow() else {
                break;
            };
            curr = next;
            continue;
        }

        let (mut classif, candidates) = assess_day(&context.journal, &curr_str);

        let prior = existing
            .as_ref()
            .and_then(|(days, _)| days.iter().find(|day| day.day == curr_str));
        let untouched = asked.as_ref().is_some_and(|days| !days.contains(&curr_str));
        let omitted = prior
            .and_then(|p| p.memory.as_ref())
            .is_some_and(|(key, _)| publication.left_out.contains(key));
        let kept = prior.and_then(|prior| {
            let (key, shown) = prior.memory.as_ref()?;
            candidates
                .iter()
                .find(|c| compute_memory_key(&c.day, c.position, &c.text) == *key)
                .or_else(|| {
                    if omitted {
                        None
                    } else {
                        successor(shown, &candidates)
                    }
                })
                .cloned()
        });
        let candidates = match (kept, prior) {
            (Some(candidate), _) => {
                kept_slots += 1;
                vec![candidate]
            }
            (None, _) if omitted => Vec::new(),
            (None, Some(prior)) if untouched && prior.memory.is_none() => {
                if let Ok(state) =
                    serde_json::from_value::<DayClassification>(Value::String(prior.state.clone()))
                {
                    classif = state;
                }
                Vec::new()
            }
            (None, _) => candidates,
        };
        day_reports.push(DayReport {
            day: curr_str.clone(),
            classification: classif,
        });

        if !candidates.is_empty() {
            let slot_id = format!("S{:02}", slot_counter);
            slot_counter += 1;

            let placeholder_only = candidates.iter().all(|c| c.placeholder);
            let oversize = candidates.iter().all(|c| c.word_count > 90);

            let mut memory_ids = Vec::new();
            for candidate in &candidates {
                let mem_id = format!("M{:03}", memory_counter);
                memory_counter += 1;
                memory_ids.push(mem_id.clone());
                all_candidates.push((mem_id, candidate.clone()));
            }

            slots.push(Slot {
                slot_id,
                coordinate: curr_str,
                candidates,
                memory_ids,
                placeholder_only,
                oversize,
            });
        }

        let Ok(next) = curr.tomorrow() else {
            break;
        };
        curr = next;
    }

    let kept = existing
        .filter(|_| !slots.is_empty() && kept_slots == slots.len())
        .map(|(_, selection)| selection);
    let state = WeeklyReflectionState {
        publication,
        start_day,
        end_day,
        today,
        generated_at,
        day_reports,
        slots,
        all_candidates,
        said,
        has_experiences,
        kept,
    };

    Ok(PrePostState::WeeklyReflection(state))
}

pub fn unavailable_before_generate(state: &PrePostState) -> Option<&'static str> {
    match state {
        PrePostState::WeeklyReflection(state) if state.publication.finish_only => Some(ALL_KEPT),
        PrePostState::WeeklyReflection(state) if state.slots.is_empty() => Some("zero_slots"),
        PrePostState::WeeklyReflection(state) if state.kept.is_some() => Some(ALL_KEPT),
        PrePostState::WeeklyReflection(state)
            if state.slots.iter().all(|slot| slot.candidates.len() == 1) =>
        {
            Some(SINGLE_CHOICE)
        }
        _ => None,
    }
}

pub fn apply_prompt_override(
    prepared: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::WeeklyReflection(state) = state else {
        return Err(stage_error(
            "prompt_override",
            "weekly_reflection",
            prepared,
            "mismatched pre-state for weekly_reflection",
        ));
    };

    if state.slots.is_empty() {
        return Ok(());
    }

    let mut slots_json = Vec::new();
    let mut memories_json = Vec::new();

    for slot in &state.slots {
        slots_json.push(json!({
            "slot": slot.slot_id,
            "coordinate": slot.coordinate,
            "ids": slot.memory_ids,
            "placeholder_only": slot.placeholder_only,
            "oversize": slot.oversize,
        }));
    }

    for (mem_id, cand) in &state.all_candidates {
        memories_json.push(json!({
            "id": mem_id,
            "day": cand.day,
            "text": cand.text,
            "placeholder": cand.placeholder,
        }));
    }

    let packet = json!({
        "week": [state.start_day, state.end_day],
        "slots": slots_json,
        "memories": memories_json,
    });

    let packet_str = serde_json::to_string(&packet).map_err(|e| {
        stage_error(
            "prompt_override",
            "weekly_reflection",
            prepared,
            e.to_string(),
        )
    })?;

    prepared
        .config
        .insert("transcript".to_owned(), Value::String(packet_str));
    prepared.config.remove("prompt");

    let mut slot_props = Map::new();
    let mut slot_required = Vec::new();

    for slot in &state.slots {
        slot_required.push(Value::String(slot.slot_id.clone()));
        let id_enums = slot
            .memory_ids
            .iter()
            .map(|id| Value::String(id.clone()))
            .collect::<Vec<_>>();
        slot_props.insert(
            slot.slot_id.clone(),
            json!({
                "type": "string",
                "enum": id_enums,
            }),
        );
    }

    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["selections"],
        "properties": {
            "selections": {
                "type": "object",
                "additionalProperties": false,
                "required": slot_required,
                "properties": slot_props,
            }
        }
    });

    prepared.config.insert("json_schema".to_owned(), schema);

    Ok(())
}

pub fn parse(
    response: &str,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    let PrePostState::WeeklyReflection(state) = state else {
        return Err(stage_error(
            "parse",
            "weekly_reflection",
            prepared,
            "mismatched pre-state for weekly_reflection",
        ));
    };

    let value: Value = serde_json::from_str(response).map_err(|e| {
        stage_error(
            "parse",
            "weekly_reflection",
            prepared,
            format!("response is not valid JSON: {e}"),
        )
    })?;

    let selections_obj = value
        .get("selections")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            stage_error(
                "parse",
                "weekly_reflection",
                prepared,
                "response missing 'selections' object",
            )
        })?;

    if selections_obj.len() != state.slots.len() {
        return Err(stage_error(
            "parse",
            "weekly_reflection",
            prepared,
            format!(
                "selections count {} does not match slots count {}",
                selections_obj.len(),
                state.slots.len()
            ),
        ));
    }

    let mut chosen_ids = Map::new();
    for slot in &state.slots {
        let mem_id = selections_obj
            .get(&slot.slot_id)
            .and_then(Value::as_str)
            .ok_or_else(|| {
                stage_error(
                    "parse",
                    "weekly_reflection",
                    prepared,
                    format!("missing selection for slot '{}'", slot.slot_id),
                )
            })?;
        if !slot.memory_ids.iter().any(|id| id == mem_id) {
            return Err(stage_error(
                "parse",
                "weekly_reflection",
                prepared,
                format!(
                    "selection '{mem_id}' is not in valid IDs for slot '{}'",
                    slot.slot_id
                ),
            ));
        }
        chosen_ids.insert(slot.slot_id.clone(), Value::String(mem_id.to_owned()));
    }

    Ok(ParsedOutput::Json(Value::Object(chosen_ids)))
}

pub fn commit(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let PrePostState::WeeklyReflection(state) = state else {
        return Err(stage_error(
            "commit",
            "weekly_reflection",
            prepared,
            "mismatched pre-state for weekly_reflection",
        ));
    };

    let ParsedOutput::Json(Value::Object(chosen_map)) = parsed else {
        return Err(stage_error(
            "commit",
            "weekly_reflection",
            prepared,
            "expected Json parsed output",
        ));
    };

    let model_str = get_model_identifier(prepared)?;

    let mut selected_candidates = Vec::new();
    for slot in &state.slots {
        let mem_id = chosen_map
            .get(&slot.slot_id)
            .and_then(Value::as_str)
            .ok_or_else(|| {
                stage_error(
                    "commit",
                    "weekly_reflection",
                    prepared,
                    format!("missing chosen slot {}", slot.slot_id),
                )
            })?;
        let (_id, cand) = state
            .all_candidates
            .iter()
            .find(|(id, _)| id == mem_id)
            .ok_or_else(|| {
                stage_error(
                    "commit",
                    "weekly_reflection",
                    prepared,
                    format!("candidate '{mem_id}' not found"),
                )
            })?;
        selected_candidates.push(cand.clone());
    }

    let (markdown, document) =
        assemble_page(state, "model", Some(&model_str), &selected_candidates)?;

    Ok(CommitPlan::Write(WriteIntent::WeeklyReflection {
        publication: Box::new(state.publication.clone()),
        start: state.start_day.clone(),
        markdown,
        document,
    }))
}

pub fn unavailable_commit(
    reason: &str,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let PrePostState::WeeklyReflection(state) = state else {
        return Err(stage_error(
            "unavailable_commit",
            "weekly_reflection",
            prepared,
            "mismatched pre-state for weekly_reflection",
        ));
    };

    if state.publication.finish_only {
        // No new content. The writer verifies both existing files under lock.
        return Ok(CommitPlan::Write(WriteIntent::WeeklyReflection {
            publication: Box::new(state.publication.clone()),
            start: state.start_day.clone(),
            markdown: Document::plain(String::new()),
            document: String::new(),
        }));
    }
    if let Some(kept) = state.kept.as_ref().filter(|_| reason == ALL_KEPT) {
        let candidates = state
            .slots
            .iter()
            .filter_map(|slot| slot.candidates.first().cloned())
            .collect::<Vec<_>>();
        let (markdown, document) =
            assemble_page(state, &kept.status, kept.model.as_deref(), &candidates)?;
        return Ok(CommitPlan::Write(WriteIntent::WeeklyReflection {
            publication: Box::new(state.publication.clone()),
            start: state.start_day.clone(),
            markdown,
            document,
        }));
    }

    if reason == "zero_slots" {
        let (markdown, document) = assemble_page(state, "none", None, &[])?;
        return Ok(CommitPlan::Write(WriteIntent::WeeklyReflection {
            publication: Box::new(state.publication.clone()),
            start: state.start_day.clone(),
            markdown,
            document,
        }));
    }

    if reason == SINGLE_CHOICE {
        let candidates = state
            .slots
            .iter()
            .filter_map(|slot| slot.candidates.first().cloned())
            .collect::<Vec<_>>();
        let (markdown, document) = assemble_page(state, "direct", None, &candidates)?;
        return Ok(CommitPlan::Write(WriteIntent::WeeklyReflection {
            publication: Box::new(state.publication.clone()),
            start: state.start_day.clone(),
            markdown,
            document,
        }));
    }

    let model_str = get_model_identifier(prepared)?;
    let mut fallback_candidates = Vec::new();
    for slot in &state.slots {
        if let Some(first) = slot.candidates.first() {
            fallback_candidates.push(first.clone());
        }
    }

    let (markdown, document) =
        assemble_page(state, "fallback", Some(&model_str), &fallback_candidates)?;

    Ok(CommitPlan::Write(WriteIntent::WeeklyReflection {
        publication: Box::new(state.publication.clone()),
        start: state.start_day.clone(),
        markdown,
        document,
    }))
}

fn get_model_identifier(prepared: &PreparedTalent) -> Result<String, StageError> {
    let provider = prepared
        .config
        .get("provider")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            stage_error(
                "commit",
                "weekly_reflection",
                prepared,
                "missing provider in config",
            )
        })?;
    let model = prepared
        .config
        .get("model")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            stage_error(
                "commit",
                "weekly_reflection",
                prepared,
                "missing model in config",
            )
        })?;
    Ok(provider_model_identifier(provider, model))
}

/// Join provider and model as `<provider>/<model>`, unless the configured
/// model id already carries that provider prefix (the bundled local model is
/// configured as `local/qwen3.5-4b`).
fn provider_model_identifier(provider: &str, model: &str) -> String {
    if model
        .strip_prefix(provider)
        .is_some_and(|rest| rest.starts_with('/'))
    {
        model.to_owned()
    } else {
        format!("{provider}/{model}")
    }
}

#[derive(Serialize)]
struct JsonWeek<'a> {
    start: &'a str,
    end: &'a str,
}

#[derive(Serialize)]
struct JsonSelection<'a> {
    status: &'a str,
    model: Option<&'a str>,
}

#[derive(Serialize)]
struct JsonIntroItem<'a> {
    sentence: &'a str,
    ids: Vec<&'a str>,
}

#[derive(Serialize)]
struct JsonMemorySource<'a> {
    kind: &'static str,
    uri: String,
    briefing_day: &'a str,
    refs: Vec<String>,
}

#[derive(Serialize)]
struct JsonMemoryItem<'a> {
    id: String,
    key: String,
    day: &'a str,
    text: &'a str,
    source: JsonMemorySource<'a>,
}

#[derive(Serialize)]
struct JsonDayItem<'a> {
    day: &'a str,
    state: DayClassification,
    #[serde(skip_serializing_if = "Option::is_none")]
    memory_id: Option<String>,
}

#[derive(Serialize)]
struct JsonSaidSource {
    speech_file: String,
    sentence_id: i64,
    kind: &'static str,
    uri: String,
}

#[derive(Serialize)]
struct JsonSaidItem<'a> {
    id: String,
    key: String,
    day: &'a str,
    quote: &'a str,
    source: JsonSaidSource,
}

#[derive(Serialize)]
struct JsonDocument<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    silent: Option<bool>,
    version: u64,
    week: JsonWeek<'a>,
    generated_at: &'a str,
    selection: JsonSelection<'a>,
    intro: Vec<JsonIntroItem<'a>>,
    memories: Vec<JsonMemoryItem<'a>>,
    days: Vec<JsonDayItem<'a>>,
    said: Vec<JsonSaidItem<'a>>,
}

pub fn compute_memory_key(day: &str, position: usize, text: &str) -> String {
    let input = format!("{day}\n{position}\n{text}");
    let digest = Sha256::digest(input.as_bytes());
    let hex = format!("{digest:x}");
    hex[..16].to_owned()
}

/// A key for a `said` entry that holds across reruns while its source row is
/// unchanged. The `said` prefix keeps it apart from every memory key.
pub fn compute_said_key(said: &Said) -> String {
    let input = format!(
        "said\n{}\n{}\n{}\n{}",
        said.day, said.facet, said.record_id, said.quote
    );
    let digest = Sha256::digest(input.as_bytes());
    let hex = format!("{digest:x}");
    hex[..16].to_owned()
}

/// The owner's voice-backed Story quotes on one day, in record order; a
/// repeated quote is kept once and the day is capped.
fn said_on_day(
    journal: &Path,
    facets: &[String],
    day: &str,
    voices: Option<&VoiceNames>,
) -> Vec<Said> {
    let mut said = Vec::new();
    let mut seen = BTreeSet::new();
    for facet in facets {
        let Ok(records) = load_activity_records(journal, facet, day, false) else {
            continue;
        };
        // Thinking's reading of a Strava workout is body data, which no talent reads.
        for record in records
            .into_iter()
            .filter(|record| !solstone_core_format::content::is_strava_reading(record))
        {
            let Some(record_id) = record
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
            else {
                continue;
            };
            // The words rest on the conversation's segments; once the owner has
            // deleted every one of them, the weekly does not bring the words back.
            if !keeps_a_segment(journal, day, &record) {
                continue;
            }
            let Some(body) = record
                .get("story")
                .and_then(Value::as_object)
                .and_then(|s| s.get("body"))
                .and_then(Value::as_str)
            else {
                continue;
            };
            let Some(owner_lines) =
                crate::story::owner_heard_sentences(journal, day, &record, voices)
            else {
                continue;
            };

            for passage in extract_passages(body) {
                if !solstone_core_format::unspaced::has_three_words(passage) {
                    continue;
                }
                if let Some((index, span)) = solstone_core_transcripts::unique_owner_span(
                    passage,
                    owner_lines.iter().map(|line| line.text.as_str()),
                ) {
                    let words = span
                        .to_lowercase()
                        .split(|c: char| !c.is_alphanumeric())
                        .filter(|w| !w.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                    if seen.insert(words) {
                        said.push(Said {
                            speech_file: owner_lines[index].file.clone(),
                            sentence_id: owner_lines[index].sentence_id,
                            day: day.to_owned(),
                            facet: facet.clone(),
                            record_id: record_id.to_owned(),
                            quote: span.to_owned(),
                        });
                    }
                }
            }
        }
    }
    said.truncate(SAID_PER_DAY);
    said
}

/// Keep a passage only when it identifies one complete-word source span.
#[cfg(test)]
fn matched_owner_span<'a>(passage: &str, owner_lines: &'a [String]) -> Option<&'a str> {
    solstone_core_transcripts::unique_owner_span(passage, owner_lines.iter().map(String::as_str))
        .map(|(_, span)| span)
}

fn extract_passages(body: &str) -> Vec<&str> {
    let mut passages = Vec::new();
    let mut rest = body;
    while let Some(opening) = rest.chars().next() {
        rest = &rest[opening.len_utf8()..];
        let closing = match opening {
            '"' => "\"",
            '\u{201c}' => "\u{201d}",
            '\u{2018}' => "\u{2019}",
            '「' => "」",
            '『' => "』",
            '«' => "»",
            // German closes with the mark English opens with.
            '„' => "\u{201c}\u{201d}",
            _ => continue,
        };
        // A mark that is never closed opens nothing.
        let Some((passage, after)) = rest.split_once(|c: char| closing.contains(c)) else {
            continue;
        };
        let passage = passage.trim();
        if !passage.is_empty() {
            passages.push(passage);
        }
        rest = after;
    }
    passages
}

/// Whether any segment the activity names is still in the journal, looked up
/// the way the Story writer found its audio. A deleted segment's directory
/// stays behind as its tombstone, so it counts only while live; one whose
/// state cannot be read does not keep the words. With no stream, a body window
/// sharing the key isn't the activity's segment and keeps nothing.
fn keeps_a_segment(journal: &Path, day: &str, record: &Map<String, Value>) -> bool {
    let day_dir = journal.join("chronicle").join(day);
    let stream = record.get("stream").and_then(Value::as_str);
    let streams = fs::read_dir(&day_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| stream.is_none_or(|stream| entry.file_name() == stream))
        .map(|entry| (entry.file_name(), entry.path()))
        .collect::<Vec<_>>();
    record
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|segment| {
            streams.iter().any(|(name, dir)| {
                let dir = dir.join(segment);
                is_live_segment(&dir)
                    && (stream.is_some()
                        || !name
                            .to_str()
                            .is_some_and(|name| is_body_only_dir(name, &dir)))
            }) || (stream.is_none() && is_live_segment(&day_dir.join(segment)))
        })
}

fn is_live_segment(dir: &Path) -> bool {
    dir.is_dir() && matches!(owner_deleted(dir), Ok(false))
}

pub fn extract_refs(text: &str) -> Vec<String> {
    let mut refs = Vec::new();
    let mut seen = BTreeSet::new();

    let bytes = text.as_bytes();
    let mut pos = 0;
    while let Some(sol_idx) = text[pos..].find("sol://") {
        let abs_sol = pos + sol_idx;
        let is_md_link = abs_sol >= 2 && &bytes[abs_sol - 2..abs_sol] == b"](";

        let (uri, next_pos) = if is_md_link {
            if let Some(close_idx) = text[abs_sol..].find(')') {
                let end = abs_sol + close_idx;
                (&text[abs_sol..end], end + 1)
            } else {
                (&text[abs_sol..], text.len())
            }
        } else {
            let mut end = abs_sol;
            while end < text.len() {
                let ch = text[end..].chars().next().unwrap();
                if ch.is_whitespace() || matches!(ch, ')' | ']' | '>' | '"' | '\'') {
                    break;
                }
                end += ch.len_utf8();
            }
            let raw = &text[abs_sol..end];
            let trimmed = raw.trim_end_matches(['.', ',', ';', ':', '!', '?']);
            (trimmed, end)
        };

        if !uri.is_empty() && seen.insert(uri.to_owned()) {
            refs.push(uri.to_owned());
        }

        pos = next_pos;
    }

    refs
}

pub fn normalize_markdown_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            let mut run = String::new();
            run.push(ch);
            while let Some(&next) = chars.peek() {
                if next.is_whitespace() {
                    run.push(chars.next().unwrap());
                } else {
                    break;
                }
            }
            if run.contains('\n') || run.contains('\r') {
                out.push(' ');
            } else {
                out.push_str(&run);
            }
        } else {
            out.push(ch);
        }
    }

    let trimmed = out.trim_start();
    if trimmed.is_empty() {
        return String::new();
    }

    if trimmed.starts_with('#')
        || trimmed.starts_with('-')
        || trimmed.starts_with('*')
        || trimmed.starts_with('+')
        || trimmed.starts_with('>')
        || trimmed.starts_with("```")
        || trimmed.starts_with("~~~")
    {
        return format!("\\{trimmed}");
    }

    if let Some(dot_idx) = trimmed.find('.') {
        let prefix = &trimmed[..dot_idx];
        if !prefix.is_empty() && prefix.chars().all(|c| c.is_ascii_digit()) {
            let rest = &trimmed[dot_idx + 1..];
            return format!("{prefix}\\.{rest}");
        }
    }

    trimmed.to_owned()
}

pub fn assemble_reflection(
    state: &WeeklyReflectionState,
    selection_status: &str,
    selection_model: Option<&str>,
    selected_candidates: &[Candidate],
) -> Result<(String, String), StageError> {
    assemble_page(
        state,
        selection_status,
        selection_model,
        selected_candidates,
    )
    .map(|(markdown, document)| (markdown.into_text(), document))
}

fn assemble_page(
    state: &WeeklyReflectionState,
    selection_status: &str,
    selection_model: Option<&str>,
    selected_candidates: &[Candidate],
) -> Result<(Document, String), StageError> {
    let mut sorted_candidates = selected_candidates.to_vec();
    sorted_candidates.sort_by(|a, b| a.day.cmp(&b.day));

    let n = sorted_candidates.len();
    let intro_message = (n > 0).then_some(Message::WeekMemories { count: n });
    let intro_sentence = intro_message
        .as_ref()
        .map(|message| message.render(solstone_core_window_catalog::ENGLISH));

    let mut memory_items = Vec::new();
    let mut shown_contract_ids = Vec::new();

    for cand in &sorted_candidates {
        let contract_id = format!("m-{}-{}", cand.day, cand.position);
        let key = compute_memory_key(&cand.day, cand.position, &cand.text);
        let refs = extract_refs(&cand.text);
        let uri = format!("sol://chronicle/{}/talents/morning_briefing", cand.day);

        shown_contract_ids.push(contract_id.clone());
        memory_items.push(JsonMemoryItem {
            id: contract_id,
            key,
            day: &cand.day,
            text: &cand.text,
            source: JsonMemorySource {
                kind: "briefing",
                uri,
                briefing_day: &cand.day,
                refs,
            },
        });
    }

    let intro = if let Some(sentence) = intro_sentence.as_deref() {
        vec![JsonIntroItem {
            sentence,
            ids: shown_contract_ids.iter().map(String::as_str).collect(),
        }]
    } else {
        vec![]
    };

    let mut day_items = Vec::new();
    for report in &state.day_reports {
        if let Some(cand) = sorted_candidates.iter().find(|c| c.day == report.day) {
            let contract_id = format!("m-{}-{}", cand.day, cand.position);
            day_items.push(JsonDayItem {
                day: &report.day,
                state: DayClassification::Memory,
                memory_id: Some(contract_id),
            });
        } else {
            day_items.push(JsonDayItem {
                day: &report.day,
                state: report.classification,
                memory_id: None,
            });
        }
    }

    let mut said_items = Vec::new();
    let mut said_day = "";
    let mut said_n = 0usize;
    for said in &state.said {
        if said.day != said_day {
            said_day = &said.day;
            said_n = 0;
        }
        said_items.push(JsonSaidItem {
            id: format!("s-{}-{said_n}", said.day),
            key: compute_said_key(said),
            day: &said.day,
            quote: &said.quote,
            source: JsonSaidSource {
                speech_file: said.speech_file.clone(),
                sentence_id: said.sentence_id,
                kind: "activity",
                uri: said_uri(said),
            },
        });
        said_n += 1;
    }

    let doc = JsonDocument {
        silent: state.publication.silent.then_some(true),
        version: 1,
        week: JsonWeek {
            start: &state.start_day,
            end: &state.end_day,
        },
        generated_at: &state.generated_at,
        selection: JsonSelection {
            status: selection_status,
            model: selection_model,
        },
        intro,
        memories: memory_items,
        days: day_items,
        said: said_items,
    };

    let document_str = serde_json::to_string(&doc).map_err(|e| {
        StageError::new(
            "commit",
            "weekly_reflection",
            "weekly_reflection",
            e.to_string(),
        )
    })?;

    let mut markdown_str = Document::default();
    if n == 0 && state.said.is_empty() && !state.has_experiences {
        markdown_str.push_message(Message::WeekEmpty);
        markdown_str.push_str("\n");
    }
    if let Some(message) = intro_message {
        markdown_str.push_message(message);
        markdown_str.push_str("\n\n");
        for (idx, cand) in sorted_candidates.iter().enumerate() {
            if idx > 0 {
                markdown_str.push_str("\n\n");
            }
            let date = solstone_core_time::parse_day(&cand.day).unwrap_or(state.today);
            markdown_str.push_message(Message::WeekDate { date });
            markdown_str.push_str("\n");
            markdown_str.push_str(&normalize_markdown_text(&cand.text));
            append_source_link(&mut markdown_str, &doc.memories[idx].source.uri);
        }
        markdown_str.push_str("\n");
    }

    if !state.said.is_empty() {
        if !markdown_str.is_empty() {
            markdown_str.push_str("\n");
        }
        markdown_str.push_message(Message::WeekSaid);
        let mut heading_day = "";
        for said in &state.said {
            if said.day != heading_day {
                heading_day = &said.day;
                let date = solstone_core_time::parse_day(&said.day).unwrap_or(state.today);
                markdown_str.push_str("\n\n");
                markdown_str.push_message(Message::WeekDate { date });
            }
            let quote = normalize_markdown_text(&format!("\"{}\"", said.quote));
            markdown_str.push_str("\n");
            markdown_str.push_str(&quote);
            append_source_link(&mut markdown_str, &said_uri(said));
        }
        markdown_str.push_str("\n");
    }

    Ok((markdown_str, document_str))
}

fn append_source_link(markdown: &mut Document, uri: &str) {
    markdown.push_str("\n[");
    markdown.push_message(Message::WeekSource);
    markdown.push_str("](");
    markdown.push_str(uri);
    markdown.push_str(")");
}

fn said_uri(said: &Said) -> String {
    format!(
        "sol://facets/{}/activities/{}#{}",
        said.facet, said.day, said.record_id
    )
}

pub fn write_page(
    journal: &Path,
    start: &str,
    markdown: &str,
    document: &str,
) -> Result<(), StageError> {
    write_page_with_sources(
        journal,
        start,
        None,
        &Document::plain(markdown.to_owned()),
        document,
        &[],
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn write_page_with_sources(
    journal: &Path,
    start: &str,
    expected: Option<&Publication>,
    markdown: &Document,
    document: &str,
    sources: &[solstone_core_format::content::ConsumedOriginal],
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), StageError> {
    crate::writers::check_cancellation(cancellation).map_err(|detail| {
        StageError::new("cancel", "weekly_reflection", "weekly_reflection", detail)
    })?;
    let fail =
        |detail: String| StageError::new("write", "weekly_reflection", "weekly_reflection", detail);
    let locale = expected.map_or(solstone_core_cli_copy::ENGLISH, |p| p.locale.as_str());
    let date = solstone_core_time::parse_day(start).ok_or_else(|| {
        fail(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.day.invalid",
            [("day", &start)],
        ))
    })?;
    let marker = solstone_core_journal_io::week_publication_path(journal, start);
    let _lock = solstone_core_journal_io::hold_lock(&marker, Default::default())
        .map_err(|e| fail(e.to_string()))?;
    let today = pinned_or_utc_now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .date();
    let (current, _) = inspect_week(
        journal,
        date,
        today,
        expected.map_or("", |p| &p.target),
        locale,
    )
    .map_err(fail)?;
    if expected.is_some_and(|p| *p != current) {
        return Err(fail(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.week.wait",
            [("day", &start)],
        )));
    }
    if current.finish_only {
        return finish_publication(journal, start).map_err(|e| fail(e.to_string()));
    }
    let target_dir = journal.join("reflections/weekly");
    fs::create_dir_all(&target_dir).map_err(|e| {
        StageError::new(
            "write",
            "weekly_reflection",
            "weekly_reflection",
            format!("failed to create directory {}: {e}", target_dir.display()),
        )
    })?;

    let md_path = target_dir.join(format!("{start}.md"));
    let json_path = target_dir.join(format!("{start}.json"));

    // A prior finish log can be scanned while either file is being replaced.
    // Only our own interrupted first write can authorize a Markdown-only retry.
    let receipt = PublicationMarker {
        markdown: digest(markdown.as_bytes()),
        document: digest(document.as_bytes()),
        previous_markdown: current.sources.get("markdown").cloned(),
        previous_document: current.sources.get(start).cloned(),
    };
    let receipt = serde_json::to_string(&receipt).map_err(|e| fail(e.to_string()))?;
    crate::writers::write_output(marker, &receipt).map_err(|e| fail(e.to_string()))?;
    crate::writers::write_markdown_with_sources_cancellable(
        journal,
        md_path.clone(),
        markdown,
        sources,
        cancellation,
    )
    .map_err(|error| {
        StageError::new(
            "write",
            "weekly_reflection",
            "weekly_reflection",
            format!(
                "failed to write markdown sources {}: {error}",
                md_path.display()
            ),
        )
    })?;
    crate::writers::write_output_with_sources_cancellable(
        json_path.clone(),
        document,
        sources,
        cancellation,
    )
    .map_err(|error| {
        StageError::new(
            "write",
            "weekly_reflection",
            "weekly_reflection",
            format!(
                "failed to write document sources {}: {error}",
                json_path.display()
            ),
        )
    })?;

    finish_publication(journal, start).map_err(|e| fail(e.to_string()))
}

fn assess_day(journal: &Path, day: &str) -> (DayClassification, Vec<Candidate>) {
    let day_dir = journal.join("chronicle").join(day);
    let meta = match fs::metadata(&day_dir) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return (DayClassification::NothingShared, Vec::new());
        }
        Err(_) => {
            return (DayClassification::Unreadable, Vec::new());
        }
    };

    if !meta.is_dir() {
        return (DayClassification::Unreadable, Vec::new());
    }

    // Calendar notes and body records are not something the owner shared that day.
    let has_segments = match iter_segments(journal, solstone_core_journal_io::PathOrDay::Day(day)) {
        Ok(segments) => segments
            .iter()
            .any(|segment| !solstone_core_segment::holds_nothing_the_owner_did(journal, segment)),
        Err(_) => return (DayClassification::Unreadable, Vec::new()),
    };

    if !has_segments {
        return (DayClassification::NothingShared, Vec::new());
    }

    let briefing_path = day_dir.join("talents/morning_briefing.json");
    let bytes = match fs::read(&briefing_path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return (DayClassification::NotReady, Vec::new());
        }
        Err(_) => {
            return (DayClassification::Unreadable, Vec::new());
        }
    };

    let val: Value = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(_) => return (DayClassification::Unreadable, Vec::new()),
    };

    let obj = match val.as_object() {
        Some(o) => o,
        None => return (DayClassification::Unreadable, Vec::new()),
    };

    let yesterday_arr = match obj.get("yesterday").and_then(Value::as_array) {
        Some(a) => a,
        None => return (DayClassification::Unreadable, Vec::new()),
    };

    let candidates = extract_candidates(day, yesterday_arr);
    if candidates.is_empty() {
        (DayClassification::NotOnPage, Vec::new())
    } else {
        (DayClassification::NotOnPage, candidates)
    }
}

pub fn extract_candidates(day: &str, yesterday_arr: &[Value]) -> Vec<Candidate> {
    let mut initial: Vec<Candidate> = Vec::new();
    let mut seen_norm = BTreeSet::new();

    let re = placeholder_regex();

    for (pos, val) in yesterday_arr.iter().enumerate() {
        let Some(s) = val.as_str() else { continue };
        let trimmed = s.trim();
        if trimmed.is_empty() {
            continue;
        }

        let norm = trimmed
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if !seen_norm.insert(norm) {
            continue;
        }

        let is_placeholder = re.is_match(trimmed);
        let word_count = trimmed.split_whitespace().count();

        initial.push(Candidate {
            day: day.to_owned(),
            position: pos,
            text: s.to_owned(),
            placeholder: is_placeholder,
            word_count,
        });
    }

    if initial.is_empty() {
        return Vec::new();
    }

    initial.sort_by(|a, b| {
        a.placeholder
            .cmp(&b.placeholder)
            .then_with(|| (a.word_count > 90).cmp(&(b.word_count > 90)))
            .then_with(|| a.word_count.cmp(&b.word_count))
            .then_with(|| a.position.cmp(&b.position))
    });

    let has_non_placeholder = initial.iter().any(|c| !c.placeholder);
    if has_non_placeholder {
        initial.retain(|c| !c.placeholder);
    }

    let has_fits_word_limit = initial.iter().any(|c| c.word_count <= 90);
    if has_fits_word_limit {
        initial.retain(|c| c.word_count <= 90);
    }

    initial.truncate(3);
    initial
}

fn configured_day(prepared: &PreparedTalent) -> String {
    prepared
        .config
        .get("day")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn provider_model_identifier_does_not_repeat_the_provider() {
        assert_eq!(
            provider_model_identifier("local", "local/qwen3.5-4b"),
            "local/qwen3.5-4b"
        );
        assert_eq!(
            provider_model_identifier("google", "gemini-custom-flash-test"),
            "google/gemini-custom-flash-test"
        );
        assert_eq!(
            provider_model_identifier("local", "localish/model"),
            "local/localish/model"
        );
    }

    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    struct StageClockGuard;
    impl Drop for StageClockGuard {
        fn drop(&mut self) {
            set_pinned_stage_now(None);
        }
    }

    fn pin_stage_now(dt_str: &str) -> StageClockGuard {
        set_pinned_stage_now(Some(dt_str.parse::<Timestamp>().unwrap()));
        StageClockGuard
    }

    fn write_denver_journal_config(journal: &Path) {
        let cfg_dir = journal.join("config");
        fs::create_dir_all(&cfg_dir).unwrap();
        fs::write(
            cfg_dir.join("journal.json"),
            r#"{"identity":{"timezone":"America/Denver","region":"US"},"providers":{"active":{"provider":"google","model":"gemini"}}}"#,
        )
        .unwrap();
    }

    #[test]
    fn test_compute_memory_key() {
        let key1 = compute_memory_key("20260308", 0, "Juliet presented the Verona platform.");
        assert_eq!(key1, "5af81e9aa81d98a1");

        let key2 = compute_memory_key("20260920", 1, "see ([n](sol://facets/work/news/20260326)).");
        assert_eq!(key2, "328313e3c1c3de17");

        let key3 = compute_memory_key("20260920", 0, "Speaker_2 joined the call.");
        assert_eq!(key3, "7f3b46a4e97d4c3c");

        assert_ne!(
            compute_memory_key("20260309", 0, "Juliet presented the Verona platform."),
            "5af81e9aa81d98a1"
        );
        assert_ne!(
            compute_memory_key("20260308", 1, "Juliet presented the Verona platform."),
            "5af81e9aa81d98a1"
        );
        assert_ne!(
            compute_memory_key("20260308", 0, "Other text"),
            "5af81e9aa81d98a1"
        );
    }

    #[test]
    fn test_extract_refs() {
        let text = "see ([n](sol://facets/work/news/20260326)).";
        let refs = extract_refs(text);
        assert_eq!(refs, vec!["sol://facets/work/news/20260326"]);

        let repeated = "sol://facets/work/news/20260326 and sol://facets/work/news/20260326";
        assert_eq!(
            extract_refs(repeated),
            vec!["sol://facets/work/news/20260326"]
        );

        let bare = "Visit sol://facets/work/news/20260326. Also sol://other/path, check it.";
        assert_eq!(
            extract_refs(bare),
            vec![
                "sol://facets/work/news/20260326".to_owned(),
                "sol://other/path".to_owned()
            ]
        );
    }

    #[test]
    fn test_normalize_markdown_text() {
        assert_eq!(normalize_markdown_text("hello \n world"), "hello world");
        assert_eq!(normalize_markdown_text("line1\n\n\nline2"), "line1 line2");
        assert_eq!(
            normalize_markdown_text("   hello \r\n  world   "),
            "hello world   "
        );
        assert_eq!(normalize_markdown_text("# Heading"), "\\# Heading");
        assert_eq!(normalize_markdown_text("- Bullet"), "\\- Bullet");
        assert_eq!(normalize_markdown_text("* Bullet"), "\\* Bullet");
        assert_eq!(normalize_markdown_text("+ Bullet"), "\\+ Bullet");
        assert_eq!(normalize_markdown_text("> Quote"), "\\> Quote");
        assert_eq!(normalize_markdown_text("```code"), "\\```code");
        assert_eq!(normalize_markdown_text("~~~code"), "\\~~~code");
        assert_eq!(normalize_markdown_text("1. Numbered"), "1\\. Numbered");
        assert_eq!(normalize_markdown_text("12. Item"), "12\\. Item");
        assert_eq!(normalize_markdown_text("Plain text."), "Plain text.");

        let raw_memory_text = "First part of memory.\nSecond part of memory.";
        let norm = normalize_markdown_text(raw_memory_text);
        assert_eq!(norm, "First part of memory. Second part of memory.");
        assert!(raw_memory_text.contains('\n'));
    }

    #[test]
    fn a_body_window_never_keeps_an_activity_with_no_stream() {
        use solstone_core_segment::body_twins::{BODY_STREAM, Beside, lay};
        for beside in [
            Beside::Nothing,
            Beside::BodyWindow,
            Beside::DeletedBodyWindow,
            Beside::RetiredCard,
        ] {
            let root = tempfile::tempdir().unwrap();
            let twins = lay(root.path(), "20261010", "090000_300", &[], beside);
            let plain = json!({"segments": ["090000_300"]});
            let plain = plain.as_object().unwrap();
            assert!(
                keeps_a_segment(root.path(), "20261010", plain),
                "{beside:?}"
            );
            // The owner deletes the capture.
            fs::write(twins.capture.join("tombstone.json"), "{}").unwrap();
            // An older card is live content of its own: HEAD's answer.
            let kept = beside == Beside::RetiredCard;
            assert_eq!(
                keeps_a_segment(root.path(), "20261010", plain),
                kept,
                "{beside:?}"
            );
            // Naming the body stream still reaches a live window.
            let named = json!({"segments": ["090000_300"], "stream": BODY_STREAM});
            assert_eq!(
                keeps_a_segment(root.path(), "20261010", named.as_object().unwrap()),
                matches!(beside, Beside::BodyWindow | Beside::RetiredCard),
                "{beside:?}"
            );
        }
    }

    #[test]
    fn a_day_holding_only_calendar_notes_shared_nothing() {
        let journal = tempdir().unwrap();
        fs::create_dir_all(journal.path().join("streams")).unwrap();
        fs::write(
            journal.path().join("streams/phone_calendar.json"),
            r#"{"name":"phone_calendar","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"calendar"}"#,
        )
        .unwrap();
        let day_dir = journal.path().join("chronicle/20260308");
        let notes = day_dir.join("phone_calendar/094000_300");
        fs::create_dir_all(&notes).unwrap();
        fs::write(
            notes.join(
                "calendar_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.jsonl",
            ),
            "{}\n",
        )
        .unwrap();
        assert_eq!(
            assess_day(journal.path(), "20260308").0,
            DayClassification::NothingShared
        );
        // The twin: an ordinary capture segment makes the day one with data.
        fs::create_dir_all(day_dir.join("default/120000_60")).unwrap();
        assert_eq!(
            assess_day(journal.path(), "20260308").0,
            DayClassification::NotReady
        );
    }

    #[test]
    fn test_day_states() {
        let journal = tempdir().unwrap();

        let (st1, c1) = assess_day(journal.path(), "20260308");
        assert_eq!(st1, DayClassification::NothingShared);
        assert!(c1.is_empty());

        let day_dir = journal.path().join("chronicle/20260308");
        fs::create_dir_all(day_dir.join("talents")).unwrap();
        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            r#"{"yesterday":[]}"#,
        )
        .unwrap();
        let (st2, c2) = assess_day(journal.path(), "20260308");
        assert_eq!(st2, DayClassification::NothingShared);
        assert!(c2.is_empty());

        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            r#"{"yesterday":["Usable bullet text."]}"#,
        )
        .unwrap();
        let (st3, c3) = assess_day(journal.path(), "20260308");
        assert_eq!(st3, DayClassification::NothingShared);
        assert!(c3.is_empty());

        fs::create_dir_all(day_dir.join("default/120000_60")).unwrap();

        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            r#"{"yesterday":[]}"#,
        )
        .unwrap();
        let (st4, c4) = assess_day(journal.path(), "20260308");
        assert_eq!(st4, DayClassification::NotOnPage);
        assert!(c4.is_empty());

        fs::remove_file(day_dir.join("talents/morning_briefing.json")).unwrap();
        let (st5, c5) = assess_day(journal.path(), "20260308");
        assert_eq!(st5, DayClassification::NotReady);
        assert!(c5.is_empty());

        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            "invalid json",
        )
        .unwrap();
        let (st6, c6) = assess_day(journal.path(), "20260308");
        assert_eq!(st6, DayClassification::Unreadable);
        assert!(c6.is_empty());

        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            r#"{"metadata":{}}"#,
        )
        .unwrap();
        let (st7, c7) = assess_day(journal.path(), "20260308");
        assert_eq!(st7, DayClassification::Unreadable);
        assert!(c7.is_empty());

        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            r#"{"yesterday":"string"}"#,
        )
        .unwrap();
        let (st8, c8) = assess_day(journal.path(), "20260308");
        assert_eq!(st8, DayClassification::Unreadable);
        assert!(c8.is_empty());

        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            r#"{"yesterday":["Usable bullet text."]}"#,
        )
        .unwrap();
        let (st9, c9) = assess_day(journal.path(), "20260308");
        assert_eq!(st9, DayClassification::NotOnPage);
        assert_eq!(c9.len(), 1);

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let loop_journal = tempdir().unwrap();
            let loop_day_dir = loop_journal.path().join("chronicle/20260308");
            fs::create_dir_all(loop_day_dir.join("default/120000_60")).unwrap();
            fs::create_dir_all(loop_day_dir.join("talents")).unwrap();
            let link_target = loop_day_dir.join("talents/morning_briefing.json");
            symlink(&link_target, &link_target).unwrap();
            let (st_loop, _) = assess_day(loop_journal.path(), "20260308");
            assert_eq!(st_loop, DayClassification::Unreadable);

            let loop_day_root = loop_journal.path().join("chronicle/20260309");
            symlink(&loop_day_root, &loop_day_root).unwrap();
            let (st_day_loop, _) = assess_day(loop_journal.path(), "20260309");
            assert_eq!(st_day_loop, DayClassification::Unreadable);
        }
    }

    #[test]
    fn test_candidate_selection_and_dedupe() {
        let raw = vec![
            Value::String("  Duplicate Bullet Text  ".to_owned()),
            Value::String("duplicate bullet text".to_owned()),
            Value::String("DUPLICATE   BULLET   TEXT".to_owned()),
            Value::String("Unique bullet".to_owned()),
        ];
        let candidates = extract_candidates("20260308", &raw);
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].text, "Unique bullet");
        assert_eq!(candidates[1].text, "  Duplicate Bullet Text  ");

        let day1_cands = extract_candidates("20260308", &[Value::String("Same text".to_owned())]);
        let day2_cands = extract_candidates("20260309", &[Value::String("Same text".to_owned())]);
        assert_eq!(day1_cands.len(), 1);
        assert_eq!(day2_cands.len(), 1);

        let placeholder_samples = vec![
            Value::String("Speaker_2: notes".to_owned()),
            Value::String("speaker2 did something".to_owned()),
            Value::String("SPEAKER 3 spoke".to_owned()),
            Value::String("loudspeaker 3 announcement".to_owned()),
        ];
        let cands_ph = extract_candidates("20260308", &placeholder_samples);
        assert_eq!(cands_ph.len(), 1);
        assert_eq!(cands_ph[0].text, "loudspeaker 3 announcement");
        assert!(!cands_ph[0].placeholder);
        // Speech the journal can't place, as it is written now and as it was.
        for opening in solstone_core_format::talent_display::someone_said_openings() {
            let said = Value::String(format!("{opening} \"Ship it.\""));
            let found = extract_candidates("20260308", &[said]);
            assert!(found[0].placeholder, "{opening}");
        }

        let mixed = vec![
            Value::Number(42.into()),
            Value::Bool(true),
            Value::String("   ".to_owned()),
            Value::String("".to_owned()),
            Value::String("Valid 1".to_owned()),
            Value::String("Valid 2".to_owned()),
            Value::String("Valid 3".to_owned()),
            Value::String("Valid 4".to_owned()),
        ];
        let cands_mixed = extract_candidates("20260308", &mixed);
        assert_eq!(cands_mixed.len(), 3);

        let short = Value::String("A short sentence under ninety words.".to_owned());
        let long_words = (0..100)
            .map(|i| format!("w{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let long = Value::String(long_words.clone());
        let cands_words = extract_candidates("20260308", &[short, long.clone()]);
        assert_eq!(cands_words.len(), 1);
        assert!(cands_words[0].word_count <= 90);

        let sole_oversize = extract_candidates("20260308", &[long]);
        assert_eq!(sole_oversize.len(), 1);
        assert!(sole_oversize[0].word_count > 90);
    }

    #[test]
    fn test_prompt_override() {
        let _guard = pin_stage_now("2026-03-16T18:00:00Z");
        let journal = tempdir().unwrap();
        write_denver_journal_config(journal.path());
        let context = ExecutionContext {
            journal: journal.path().to_owned(),
        };
        let day_dir = journal.path().join("chronicle/20260308");
        fs::create_dir_all(day_dir.join("default/120000_60")).unwrap();
        fs::create_dir_all(day_dir.join("talents")).unwrap();
        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            r#"{"yesterday":["Memory with $name and $$ symbols."]}"#,
        )
        .unwrap();

        let mut prepared = PreparedTalent::new(
            "weekly_reflection".to_owned(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("day".to_owned(), Value::String("20260308".to_owned())),
                ("today".to_owned(), Value::String("20260316".to_owned())),
                ("prompt".to_owned(), Value::String("old prompt".to_owned())),
            ]),
        );

        let state = build(&mut prepared, &context).unwrap();

        apply_prompt_override(&mut prepared, &state).unwrap();
        assert!(!prepared.config.contains_key("prompt"));

        let transcript: Value = serde_json::from_str(
            prepared
                .config
                .get("transcript")
                .and_then(Value::as_str)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(transcript["week"], json!(["20260308", "20260314"]));
        let memory_text = transcript["memories"][0]["text"].as_str().unwrap();
        assert!(memory_text.contains("$name"));
        assert!(memory_text.contains("$$"));

        let schema = prepared.config.get("json_schema").unwrap();
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["properties"]["selections"]["type"], "object");
        assert_eq!(
            schema["properties"]["selections"]["required"],
            json!(["S00"])
        );
        assert_eq!(
            solstone_core_generate_wire::anthropic_schema_violations(schema),
            Vec::<String>::new()
        );
    }

    /// A journal whose week starting 20260308 has two days with briefings.
    fn keep_stable_week(first: &[&str], second: &[&str]) -> tempfile::TempDir {
        let journal = tempdir().unwrap();
        write_denver_journal_config(journal.path());
        for (day, bullets) in [("20260308", first), ("20260309", second)] {
            let day_dir = journal.path().join("chronicle").join(day);
            fs::create_dir_all(day_dir.join("default/120000_60")).unwrap();
            fs::create_dir_all(day_dir.join("talents")).unwrap();
            fs::write(
                day_dir.join("talents/morning_briefing.json"),
                json!({ "yesterday": bullets }).to_string(),
            )
            .unwrap();
        }
        journal
    }

    fn weekly_prepared() -> PreparedTalent {
        PreparedTalent::new(
            "weekly_reflection".to_owned(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("day".to_owned(), Value::String("20260308".to_owned())),
                ("provider".to_owned(), Value::String("google".to_owned())),
                ("model".to_owned(), Value::String("gemini".to_owned())),
            ]),
        )
    }

    fn weekly_state(journal: &Path) -> (PreparedTalent, PrePostState) {
        let mut prepared = weekly_prepared();
        let state = build(
            &mut prepared,
            &ExecutionContext {
                journal: journal.to_owned(),
            },
        )
        .unwrap();
        (prepared, state)
    }

    fn region(root: &Path, country: &str) {
        fs::write(
            root.join("config/journal.json"),
            json!({"identity":{"region":country,"timezone":"America/Denver"}}).to_string(),
        )
        .unwrap();
    }

    fn target_plan(root: &Path, start: &str, target: &str) -> Result<CommitPlan, RuntimeOutcome> {
        let mut prepared = weekly_prepared();
        prepared.config.insert("day".into(), json!(start));
        prepared.config.insert("week_target".into(), json!(target));
        let state = build(
            &mut prepared,
            &ExecutionContext {
                journal: root.to_owned(),
            },
        )?;
        let reason = unavailable_before_generate(&state).expect("no model is needed");
        Ok(unavailable_commit(reason, &prepared, &state).unwrap())
    }

    #[test]
    fn january_fourth_fills_only_the_gap_silently_and_resumes_its_own_markdown() {
        let _guard = pin_stage_now("2027-01-04T18:00:00Z");
        let journal = tempdir().unwrap();
        let root = journal.path();
        write_denver_journal_config(root);
        for (day, bullets) in [
            (
                "20261228",
                vec!["Read the book.", "Mended the garden fence."],
            ),
            ("20270103", vec!["Shovelled the snow."]),
        ] {
            let dir = root.join("chronicle").join(day);
            fs::create_dir_all(dir.join("default/120000_60")).unwrap();
            fs::create_dir_all(dir.join("talents")).unwrap();
            fs::write(
                dir.join("talents/morning_briefing.json"),
                json!({"yesterday":bullets}).to_string(),
            )
            .unwrap();
        }
        let mut prepared = weekly_prepared();
        prepared.config.insert("day".into(), json!("20261227"));
        let state = build(
            &mut prepared,
            &ExecutionContext {
                journal: root.to_owned(),
            },
        )
        .unwrap();
        let original = publish(
            root,
            commit(ParsedOutput::Json(json!({"S00":"M001"})), &prepared, &state).unwrap(),
        );
        assert!(original.get("silent").is_none());
        let pages = root.join("reflections/weekly");
        let before =
            || ["20261227.json", "20261227.md"].map(|file| fs::read(pages.join(file)).unwrap());
        let bytes = before();
        let key = &original["memories"][0]["key"];
        fs::write(
            solstone_core_format::content::week_left_out::left_out_path(root),
            json!({"keys":[key]}).to_string(),
        )
        .unwrap();
        region(root, "ES");
        let plan = || target_plan(root, "20261228", "scheduled");
        assert!(target_plan(root, "20261227", "").is_err());
        let md = pages.join("20261228.md");
        let json = pages.join("20261228.json");
        fs::write(&json, "{").unwrap();
        assert!(plan().is_err());
        fs::remove_file(&json).unwrap();
        fs::write(&md, "a saved page").unwrap();
        assert!(plan().is_err());
        assert_eq!(fs::read_to_string(&md).unwrap(), "a saved page");
        fs::remove_file(&md).unwrap();
        let damaged = pages.join("20270102.md");
        fs::write(&damaged, "unreadable overlap").unwrap();
        assert!(plan().is_err());
        fs::remove_file(damaged).unwrap();

        let marker = solstone_core_journal_io::week_publication_path(root, "20261227");
        fs::write(&marker, "pending").unwrap();
        assert!(plan().is_err());
        fs::remove_file(marker).unwrap();
        let in_flight = plan().unwrap();
        let ask = solstone_core_system::owner_ask::record(root, "20261228", &[], true, 1).unwrap();
        assert!(plan().is_err());
        assert!(try_publish(root, in_flight).is_err());
        solstone_core_system::owner_ask::update(root, &ask.id, |_| Some(None)).unwrap();
        let in_flight = plan().unwrap();
        region(root, "US");
        assert!(try_publish(root, in_flight).is_err());
        region(root, "ES");
        let in_flight = plan().unwrap();
        fs::write(root.join("config/journal.json"), "{").unwrap();
        assert!(try_publish(root, in_flight).is_err());
        assert!(!md.exists());
        region(root, "ES");
        let block = pages.join("20261228.json.sources.json");
        fs::create_dir(&block).unwrap();
        assert!(try_publish(root, plan().unwrap()).is_err());
        assert!(!json.exists());
        assert!(solstone_core_journal_io::week_publication_pending(
            root, "20261228"
        ));
        fs::remove_dir(block).unwrap();
        let interrupted = fs::read(&md).unwrap();
        fs::write(&md, "different").unwrap();
        assert!(plan().is_err());
        fs::write(&md, interrupted).unwrap();
        let saved = publish(root, plan().unwrap());
        assert!(!solstone_core_journal_io::week_publication_pending(
            root, "20261228"
        ));
        assert_eq!(saved["silent"], true);
        assert_eq!(saved["selection"]["status"], "direct");
        assert_eq!(&saved["memories"][0]["key"], key);
        assert_eq!(saved["memories"][1]["day"], "20270103");
        assert!(plan().is_err());
        let rerun = publish(root, target_plan(root, "20261228", "").unwrap());
        assert_eq!(rerun["silent"], true);
        region(root, "US");
        assert!(target_plan(root, "20261227", "scheduled").is_err());
        assert_eq!(before(), bytes);
    }

    #[test]
    fn trash_can_finish_a_verified_interruption_but_not_an_unrelated_page() {
        use solstone_core_system::owner_ask;
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        let journal = tempdir().unwrap();
        let root = journal.path();
        write_denver_journal_config(root);
        let pages = root.join("reflections/weekly");
        let blocker = pages.join("20260308.json.sources.json");
        fs::create_dir_all(&blocker).unwrap();
        let scheduled = target_plan(root, "20260308", "scheduled").unwrap();
        assert!(try_publish(root, scheduled).is_err());
        fs::remove_dir(&blocker).unwrap();
        let md = pages.join("20260308.md");
        let ours = fs::read(&md).unwrap();
        let ask = owner_ask::record_for_trash(root, "20260309", "op", "item", &[], 3).unwrap();
        owner_ask::update(root, &ask.id, |current| {
            let mut next = current.clone();
            next.thaw_done = true;
            next.week_pages.insert(
                "20260308".into(),
                owner_ask::WeekStep {
                    attempts: 1,
                    ..Default::default()
                },
            );
            Some(Some(next))
        })
        .unwrap();
        region(root, "ES");
        let repair = || target_plan(root, "20260308", "repair");
        fs::write(&md, "a different page").unwrap();
        assert!(repair().is_err());
        fs::write(&md, &ours).unwrap();
        // A second failure must leave proof of the Markdown already on disk.
        let before_md = pages.join("20260308.md.sources.json");
        fs::create_dir(&before_md).unwrap();
        let mut changed = repair().unwrap();
        if let CommitPlan::Write(WriteIntent::WeeklyReflection { markdown, .. }) = &mut changed {
            *markdown = Document::plain("new words".to_owned());
        }
        assert!(try_publish(root, changed).is_err());
        assert_eq!(fs::read(&md).unwrap(), ours);
        fs::remove_dir(before_md).unwrap();
        assert!(can_resume_week(root, "20260308"));
        assert_eq!(publish(root, repair().unwrap())["silent"], true);
        assert!(!solstone_core_journal_io::week_publication_pending(
            root, "20260308"
        ));
    }

    #[test]
    fn a_completed_pair_finishes_without_rewriting_and_a_stale_marker_never_authorizes_it() {
        let journal = keep_stable_week(&FIRST, &SECOND);
        let root = journal.path();
        first_page(root);
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        let start = "20260308";
        let marker = solstone_core_journal_io::week_publication_path(root, start);
        let pair = || {
            ["md", "json"].map(|suffix| {
                fs::read(root.join(format!("reflections/weekly/{start}.{suffix}"))).unwrap()
            })
        };
        let original = pair();
        let mut receipt = PublicationMarker {
            markdown: digest(&original[0]),
            document: digest(&original[1]),
            previous_document: None,
            previous_markdown: None,
        };
        fs::write(&marker, serde_json::to_vec(&receipt).unwrap()).unwrap();
        let plan = target_plan(root, start, "scheduled").unwrap();
        let CommitPlan::Write(WriteIntent::WeeklyReflection { publication, .. }) = plan else {
            panic!("weekly completion")
        };
        assert!(publication.finish_only);
        write_page_with_sources(
            root,
            start,
            Some(&publication),
            &Document::plain(String::new()),
            "",
            &[],
            &solstone_core_generate::Cancellation::never(),
        )
        .unwrap();
        assert!(!marker.exists());
        receipt.markdown = digest(b"something else");
        fs::write(&marker, serde_json::to_vec(&receipt).unwrap()).unwrap();
        assert!(target_plan(root, start, "scheduled").is_err());
        assert!(target_plan(root, start, "").is_err());
        assert_eq!(pair(), original);
    }

    #[test]
    fn historical_replacement_requires_the_same_open_ask_and_readable_original() {
        use solstone_core_system::owner_ask;
        let journal = keep_stable_week(&FIRST, &SECOND);
        let root = journal.path();
        first_page(root);
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        region(root, "ES");
        let repair = || target_plan(root, "20260308", "repair");
        let open = |at| {
            let ask = owner_ask::record(root, "20260308", &[], true, at).unwrap();
            owner_ask::update(root, &ask.id, |current| {
                let mut next = current.clone();
                next.thaw_done = true;
                next.week_pages.insert(
                    "20260308".into(),
                    owner_ask::WeekStep {
                        attempts: 1,
                        ..Default::default()
                    },
                );
                Some(Some(next))
            })
            .unwrap();
            ask.id
        };
        assert!(repair().is_err());
        let id = open(1);
        let in_flight = repair().unwrap();
        let pages = root.join("reflections/weekly");
        let path = pages.join("20260308.json");
        let old = fs::read(&path).unwrap();
        owner_ask::update(root, &id, |_| Some(None)).unwrap();
        assert!(try_publish(root, in_flight).is_err());
        open(2);
        let in_flight = repair().unwrap();
        fs::write(&path, "{").unwrap();
        assert!(try_publish(root, in_flight).is_err());
        assert!(repair().is_err());
        fs::write(&path, &old).unwrap();
        let block = pages.join("20260308.json.sources.json");
        fs::create_dir(&block).unwrap();
        assert!(try_publish(root, repair().unwrap()).is_err());
        assert_eq!(fs::read(&path).unwrap(), old);
        assert!(solstone_core_journal_io::week_publication_pending(
            root, "20260308"
        ));
        fs::remove_dir(block).unwrap();
        assert_eq!(publish(root, repair().unwrap())["silent"], true);
        assert!(!solstone_core_journal_io::week_publication_pending(
            root, "20260308"
        ));
        owner_ask::record_for_trash(root, "20260309", "op", "item", &[], 3).unwrap();
        assert!(target_plan(root, "20260309", "scheduled").is_err());
    }

    fn publish(journal: &Path, plan: CommitPlan) -> Value {
        try_publish(journal, plan).unwrap()
    }

    fn try_publish(journal: &Path, plan: CommitPlan) -> Result<Value, StageError> {
        let CommitPlan::Write(WriteIntent::WeeklyReflection {
            start,
            markdown,
            document,
            publication,
        }) = plan
        else {
            panic!("expected a weekly page");
        };
        write_page_with_sources(
            journal,
            &start,
            Some(&publication),
            &markdown,
            &document,
            &[],
            &solstone_core_generate::Cancellation::never(),
        )?;
        Ok(serde_json::from_str(&document).unwrap())
    }

    fn memory_keys(document: &Value) -> Vec<(String, String, String)> {
        document["memories"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                (
                    m["day"].as_str().unwrap().to_owned(),
                    m["key"].as_str().unwrap().to_owned(),
                    m["text"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }

    /// The first page of the week: the model picked each day's second bullet.
    fn first_page(journal: &Path) -> Value {
        let _guard = pin_stage_now("2026-03-16T18:00:00Z");
        let (prepared, state) = weekly_state(journal);
        assert_eq!(unavailable_before_generate(&state), None);
        let plan = commit(
            ParsedOutput::Json(json!({"S00": "M001", "S01": "M003"})),
            &prepared,
            &state,
        )
        .unwrap();
        publish(journal, plan)
    }

    const FIRST: [&str; 2] = ["Planted the tomatoes.", "Walked the long trail."];
    const SECOND: [&str; 2] = ["Fixed the fence.", "Called an old friend."];

    #[test]
    fn a_remade_week_with_every_day_unchanged_keeps_each_memory_without_a_model_call() {
        let journal = keep_stable_week(&FIRST, &SECOND);
        let before = first_page(journal.path());
        // Quotes the owner said are recomputed on every remake, never kept.
        let mut stale = before.clone();
        stale["said"] = json!([{"id":"s-20260309-0","key":"0123456789abcdef","day":"20260309","quote":"words nobody said","source":{"kind":"activity","uri":"sol://facets/work/activities/20260309#gone"}}]);
        fs::write(
            journal.path().join("reflections/weekly/20260308.json"),
            stale.to_string(),
        )
        .unwrap();
        let _guard = pin_stage_now("2026-03-17T18:00:00.250Z");
        let (prepared, state) = weekly_state(journal.path());
        assert_eq!(unavailable_before_generate(&state), Some(ALL_KEPT));
        let PrePostState::WeeklyReflection(weekly) = &state else {
            unreachable!()
        };
        assert!(weekly.slots.iter().all(|slot| slot.memory_ids.len() == 1));
        let after = publish(
            journal.path(),
            unavailable_commit(ALL_KEPT, &prepared, &state).unwrap(),
        );
        assert_eq!(memory_keys(&after), memory_keys(&before));
        assert_eq!(after["memories"], before["memories"]);
        assert_eq!(after["selection"], before["selection"]);
        assert_eq!(after["said"], json!([]));
        let built = |page: &Value| {
            solstone_core_time::parse_rfc3339(page["generated_at"].as_str().unwrap())
                .unwrap()
                .timestamp()
        };
        assert!(built(&after) > built(&before));
        assert_eq!(built(&after).subsec_millisecond(), 250);
    }

    #[test]
    fn a_week_without_a_page_picks_every_day() {
        let journal = keep_stable_week(&FIRST, &SECOND);
        let _guard = pin_stage_now("2026-03-16T18:00:00Z");
        let (_, state) = weekly_state(journal.path());
        assert_eq!(unavailable_before_generate(&state), None);
        let PrePostState::WeeklyReflection(weekly) = &state else {
            unreachable!()
        };
        assert!(weekly.slots.iter().all(|slot| slot.memory_ids.len() == 2));
    }

    #[test]
    fn a_remade_week_offers_one_memory_for_a_kept_day_and_every_candidate_for_a_changed_one() {
        let journal = keep_stable_week(&FIRST, &SECOND);
        let before = first_page(journal.path());
        fs::write(
            journal
                .path()
                .join("chronicle/20260309/talents/morning_briefing.json"),
            json!({"yesterday": ["Painted the shed.", "Read by the window.", "Baked bread."]})
                .to_string(),
        )
        .unwrap();
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        let (mut prepared, state) = weekly_state(journal.path());
        assert_eq!(unavailable_before_generate(&state), None);
        apply_prompt_override(&mut prepared, &state).unwrap();
        let packet: Value =
            serde_json::from_str(prepared.config["transcript"].as_str().unwrap()).unwrap();
        assert_eq!(packet["slots"][0]["ids"], json!(["M000"]));
        assert_eq!(packet["slots"][1]["ids"], json!(["M001", "M002", "M003"]));
        let after = publish(
            journal.path(),
            commit(
                ParsedOutput::Json(json!({"S00": "M000", "S01": "M002"})),
                &prepared,
                &state,
            )
            .unwrap(),
        );
        let (before_keys, after_keys) = (memory_keys(&before), memory_keys(&after));
        assert_eq!(after_keys[0], before_keys[0]);
        assert_ne!(after_keys[1], before_keys[1]);
        assert_eq!(after_keys[1].2, "Painted the shed.");
    }

    #[test]
    fn a_left_out_memory_on_a_kept_day_stays_left_out() {
        let journal = keep_stable_week(&FIRST, &SECOND);
        let before = first_page(journal.path());
        let left_out = before["memories"][0]["key"].as_str().unwrap().to_owned();
        fs::create_dir_all(journal.path().join("health")).unwrap();
        fs::write(
            solstone_core_format::content::week_left_out::left_out_path(journal.path()),
            json!({"keys": [left_out]}).to_string(),
        )
        .unwrap();
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        let (prepared, state) = weekly_state(journal.path());
        let after = publish(
            journal.path(),
            unavailable_commit(ALL_KEPT, &prepared, &state).unwrap(),
        );
        let solstone_core_format::content::week_left_out::LeftOut::Keys(keys) =
            solstone_core_format::content::week_left_out::read_left_out(journal.path())
        else {
            panic!("left-out marks are readable");
        };
        assert!(keys.contains(after["memories"][0]["key"].as_str().unwrap()));
        // Twin: the day not left out keeps a key the mark does not name.
        assert!(!keys.contains(after["memories"][1]["key"].as_str().unwrap()));
    }

    #[test]
    fn a_corrected_day_shows_its_memory_told_again_and_no_other_day_moves() {
        let journal = keep_stable_week(
            &[
                "You fixed the fence with Benvolio.",
                "Walked the long trail.",
            ],
            &SECOND,
        );
        // Tuesday has activity but no briefing yet, so it wasn't ready.
        fs::create_dir_all(journal.path().join("chronicle/20260310/default/120000_60")).unwrap();
        let before = {
            let _guard = pin_stage_now("2026-03-16T18:00:00Z");
            let (prepared, state) = weekly_state(journal.path());
            publish(
                journal.path(),
                commit(
                    // Candidates come shortest first: M001 is the fence.
                    ParsedOutput::Json(json!({"S00": "M001", "S01": "M003"})),
                    &prepared,
                    &state,
                )
                .unwrap(),
            )
        };
        assert_eq!(
            memory_keys(&before)[0].2,
            "You fixed the fence with Benvolio."
        );
        assert_eq!(before["days"][2]["state"], "not_ready");
        // The owner corrects Sunday; its briefing is written again. By the
        // remake, Tuesday's briefing has arrived too, but nobody asked for it.
        solstone_core_system::owner_ask::record(journal.path(), "20260308", &[], true, 1).unwrap();
        fs::write(
            journal
                .path()
                .join("chronicle/20260308/talents/morning_briefing.json"),
            json!({"yesterday": ["Walked the long trail.", "Benvolio fixed the fence while you held the ladder."]})
                .to_string(),
        )
        .unwrap();
        fs::create_dir_all(journal.path().join("chronicle/20260310/talents")).unwrap();
        fs::write(
            journal
                .path()
                .join("chronicle/20260310/talents/morning_briefing.json"),
            json!({"yesterday": ["Swam laps."]}).to_string(),
        )
        .unwrap();
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        let (prepared, state) = weekly_state(journal.path());
        // Every day is decided without the model: Sunday by its memory told
        // again, Monday kept, Tuesday as the page had it.
        assert_eq!(unavailable_before_generate(&state), Some(ALL_KEPT));
        let after = publish(
            journal.path(),
            unavailable_commit(ALL_KEPT, &prepared, &state).unwrap(),
        );
        let keys = memory_keys(&after);
        assert_eq!(keys.len(), 2);
        assert_eq!(
            keys[0].2,
            "Benvolio fixed the fence while you held the ladder."
        );
        assert_eq!(keys[1], memory_keys(&before)[1]);
        assert_eq!(after["days"][2]["state"], "not_ready");
        assert_eq!(after["selection"], before["selection"]);
    }

    #[test]
    fn a_memory_told_twice_by_two_copies_comes_back_once() {
        let journal = keep_stable_week(
            &[
                "You watched the board meeting on the Verona Platform.",
                "Walked the long trail.",
            ],
            &SECOND,
        );
        let before = {
            let _guard = pin_stage_now("2026-03-16T18:00:00Z");
            let (prepared, state) = weekly_state(journal.path());
            publish(
                journal.path(),
                commit(
                    ParsedOutput::Json(json!({"S00": "M001", "S01": "M003"})),
                    &prepared,
                    &state,
                )
                .unwrap(),
            )
        };
        assert_eq!(
            memory_keys(&before)[0].2,
            "You watched the board meeting on the Verona Platform."
        );
        solstone_core_system::owner_ask::record(journal.path(), "20260308", &[], true, 1).unwrap();
        // Two copies of one stretch, each with its bullet about the same meeting.
        fs::write(
            journal
                .path()
                .join("chronicle/20260308/talents/morning_briefing.json"),
            json!({"yesterday": [
                "You watched a recording of the board meeting on the Verona Platform.",
                "You watched a recording of the Verona Platform board meeting, where Romeo presented.",
                "Walked the long trail."
            ]})
            .to_string(),
        )
        .unwrap();
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        let (_, state) = weekly_state(journal.path());
        assert_eq!(unavailable_before_generate(&state), Some(ALL_KEPT));
        let PrePostState::WeeklyReflection(weekly) = &state else {
            unreachable!()
        };
        assert!(weekly.slots[0].candidates[0].text.contains("board meeting"));
    }

    #[test]
    fn a_memory_with_no_clear_successor_picks_its_day_again() {
        let journal = keep_stable_week(&FIRST, &SECOND);
        first_page(journal.path());
        solstone_core_system::owner_ask::record(journal.path(), "20260308", &[], true, 1).unwrap();
        fs::write(
            journal
                .path()
                .join("chronicle/20260308/talents/morning_briefing.json"),
            json!({"yesterday": ["Painted the shed.", "Read by the window."]}).to_string(),
        )
        .unwrap();
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        let (_, state) = weekly_state(journal.path());
        assert_eq!(unavailable_before_generate(&state), None);
        let PrePostState::WeeklyReflection(weekly) = &state else {
            unreachable!()
        };
        assert_eq!(weekly.slots[0].memory_ids.len(), 2);
        assert_eq!(weekly.slots[1].memory_ids.len(), 1);
    }

    #[test]
    fn a_moved_bullet_keeps_its_day_under_its_new_place() {
        let journal = keep_stable_week(&FIRST, &SECOND);
        let before = first_page(journal.path());
        // The same words, now first: told again, so the day keeps them.
        fs::write(
            journal
                .path()
                .join("chronicle/20260308/talents/morning_briefing.json"),
            json!({"yesterday": ["Walked the long trail.", "Planted the tomatoes."]}).to_string(),
        )
        .unwrap();
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        let (prepared, state) = weekly_state(journal.path());
        assert_eq!(unavailable_before_generate(&state), Some(ALL_KEPT));
        let after = publish(
            journal.path(),
            unavailable_commit(ALL_KEPT, &prepared, &state).unwrap(),
        );
        let (before, after) = (memory_keys(&before), memory_keys(&after));
        assert_eq!(after[0].2, before[0].2);
        assert_eq!(after[1], before[1]);
    }

    #[test]
    fn a_page_with_malformed_content_stays_untouched() {
        let journal = keep_stable_week(&FIRST, &SECOND);
        first_page(journal.path());
        fs::write(journal.path().join("reflections/weekly/20260308.json"), "{").unwrap();
        let _guard = pin_stage_now("2026-03-17T18:00:00Z");
        assert!(
            build(
                &mut weekly_prepared(),
                &ExecutionContext {
                    journal: journal.path().to_owned()
                }
            )
            .is_err()
        );
    }

    #[test]
    fn test_week_guard() {
        let _guard = pin_stage_now("2026-09-30T18:00:00Z");
        let journal = tempdir().unwrap();
        write_denver_journal_config(journal.path());
        let context = ExecutionContext {
            journal: journal.path().to_owned(),
        };

        let check_fail = |day_val: Option<&str>| {
            let mut config = Map::new();
            if let Some(d) = day_val {
                config.insert("day".to_owned(), Value::String(d.to_owned()));
            }
            let mut prepared = PreparedTalent::new("weekly_reflection".to_owned(), config);
            let result = build(&mut prepared, &context);
            assert!(matches!(result, Err(RuntimeOutcome::StageFailed(_))));
            assert!(!journal.path().join("reflections/weekly").exists());
        };

        check_fail(None);
        check_fail(Some("20260930"));
        check_fail(Some("20990104"));
        check_fail(Some("20260927"));

        let mut prep_ok = PreparedTalent::new(
            "weekly_reflection".to_owned(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("day".to_owned(), Value::String("20200105".to_owned())),
            ]),
        );
        let res_ok = build(&mut prep_ok, &context);
        assert!(res_ok.is_ok());
    }

    #[test]
    fn test_attribution() {
        let _guard = pin_stage_now("2026-09-30T18:00:00Z");
        let journal = tempdir().unwrap();
        write_denver_journal_config(journal.path());
        let context = ExecutionContext {
            journal: journal.path().to_owned(),
        };

        let day1 = journal.path().join("chronicle/20260920");
        fs::create_dir_all(day1.join("default/120000_60")).unwrap();
        fs::create_dir_all(day1.join("talents")).unwrap();
        fs::write(
            day1.join("talents/morning_briefing.json"),
            r#"{"yesterday":["Target memory bullet."]}"#,
        )
        .unwrap();

        let day2 = journal.path().join("chronicle/20260921");
        fs::create_dir_all(day2.join("default/120000_60")).unwrap();
        fs::create_dir_all(day2.join("talents")).unwrap();
        fs::write(
            day2.join("talents/morning_briefing.json"),
            r#"{"yesterday":["Decoy memory bullet."]}"#,
        )
        .unwrap();

        let mut prepared = PreparedTalent::new(
            "weekly_reflection".to_owned(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("day".to_owned(), Value::String("20260920".to_owned())),
                ("provider".to_owned(), Value::String("google".to_owned())),
                ("model".to_owned(), Value::String("gemini".to_owned())),
            ]),
        );

        let pre_state = build(&mut prepared, &context).unwrap();
        let PrePostState::WeeklyReflection(ref state) = pre_state else {
            panic!("expected weekly reflection state");
        };
        assert_eq!(state.slots.len(), 2);

        let parsed_both = ParsedOutput::Json(json!({"S00": "M000", "S01": "M001"}));
        let plan = commit(parsed_both, &prepared, &pre_state).unwrap();
        let CommitPlan::Write(WriteIntent::WeeklyReflection { document, .. }) = plan else {
            panic!("expected Write plan");
        };

        let doc: Value = serde_json::from_str(&document).unwrap();
        let m0 = &doc["memories"][0];
        assert_eq!(m0["day"], "20260920");
        assert_eq!(m0["source"]["briefing_day"], "20260920");
        assert_eq!(m0["text"], "Target memory bullet.");
    }

    #[test]
    fn test_intro() {
        let state = WeeklyReflectionState {
            publication: Default::default(),
            start_day: "20260308".to_owned(),
            end_day: "20260314".to_owned(),
            today: jiff::civil::date(2026, 3, 16),
            generated_at: "2026-03-15T18:00:00Z".to_owned(),
            day_reports: vec![],
            slots: vec![],
            all_candidates: vec![],
            said: vec![],
            has_experiences: false,
            kept: None,
        };

        let (md0, doc0_str) = assemble_reflection(&state, "none", None, &[]).unwrap();
        assert_eq!(md0, "nothing from this week is on this page.\n");
        let doc0: Value = serde_json::from_str(&doc0_str).unwrap();
        assert_eq!(doc0["intro"], json!([]));

        let cand1 = Candidate {
            day: "20260308".to_owned(),
            position: 0,
            text: "Single memory".to_owned(),
            placeholder: false,
            word_count: 2,
        };
        let (md1, doc1_str) =
            assemble_reflection(&state, "model", Some("model"), std::slice::from_ref(&cand1))
                .unwrap();
        assert!(md1.starts_with("your week, a memory from one day.\n\n"));
        let doc1: Value = serde_json::from_str(&doc1_str).unwrap();
        assert_eq!(
            doc1["intro"][0],
            json!({
                "sentence": "your week, a memory from one day.",
                "ids": ["m-20260308-0"]
            })
        );

        let cand2 = Candidate {
            day: "20260309".to_owned(),
            position: 0,
            text: "Second memory".to_owned(),
            placeholder: false,
            word_count: 2,
        };
        let cand3 = Candidate {
            day: "20260310".to_owned(),
            position: 0,
            text: "Third memory".to_owned(),
            placeholder: false,
            word_count: 2,
        };
        let (md3, doc3_str) =
            assemble_reflection(&state, "model", Some("model"), &[cand1, cand2, cand3]).unwrap();
        assert!(md3.starts_with("your week, a memory from each of 3 days.\n\n"));
        let doc3: Value = serde_json::from_str(&doc3_str).unwrap();
        assert_eq!(
            doc3["intro"][0],
            json!({
                "sentence": "your week, a memory from each of 3 days.",
                "ids": ["m-20260308-0", "m-20260309-0", "m-20260310-0"]
            })
        );
    }

    /// Thinking's reading of a Strava workout never reaches the weekly input,
    /// even with words in the owner's voice under it; the same record in a
    /// capture stream does.
    #[test]
    fn said_takes_nothing_from_a_reading_of_a_strava_workout() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let write = |path: &str, text: String| {
            let p = root.path().join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        write(
            "config/journal.json",
            json!({"identity":{"name":"Jordan Rivers","region":"US"}}).to_string(),
        );
        write(
            "entities/jordan/entity.json",
            json!({"id":"jordan","name":"Jordan Rivers","type":"Person","is_principal":true})
                .to_string(),
        );
        for stream in ["import.strava", "phone"] {
            write(
                &format!("chronicle/20260309/{stream}/070000_300/audio.jsonl"),
                r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"a long run along the river"}"#
                    .into(),
            );
            write(
                &format!("chronicle/20260309/{stream}/070000_300/talents/speaker_labels.json"),
                json!({"labels":[{"sentence_id":1,"speaker":"jordan","method":"user_confirmed"}]})
                    .to_string(),
            );
        }
        let row = |stream: &str| {
            json!({
                "id":format!("exercise_{stream}"),
                "activity":"exercise",
                "stream":stream,
                "segments":["070000_300"],
                "story":{"body":"You said \"a long run along the river\"."}
            })
            .to_string()
                + "\n"
        };
        let path = "facets/work/activities/20260309.jsonl";
        let said = |root: &Path| {
            said_on_day(
                root,
                &["work".to_owned()],
                "20260309",
                crate::transcript::voice_names(root).as_ref(),
            )
        };
        write(path, row("import.strava"));
        assert!(said(root.path()).is_empty());
        write(path, row("import.strava") + &row("phone"));
        let quotes = said(root.path());
        assert_eq!(quotes.len(), 1);
        assert_eq!(quotes[0].record_id, "exercise_phone");
    }

    #[test]
    fn a_passage_is_read_in_each_languages_quote_marks() {
        let body =
            "“one” ‘two’ \"three\" 「四」 『五』 « six » „sieben“ and „osiem” «open “nine” ‘open";
        assert_eq!(
            extract_passages(body),
            [
                "one", "two", "three", "四", "五", "six", "sieben", "osiem", "nine"
            ]
        );
    }

    #[test]
    fn said_keeps_the_owners_quotes_in_unspaced_writing() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let write = |path: &str, text: String| {
            let p = root.path().join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        write(
            "config/journal.json",
            json!({"identity":{"name":"Jordan Rivers","region":"US"}}).to_string(),
        );
        write(
            "entities/jordan/entity.json",
            json!({"id":"jordan","name":"Jordan Rivers","type":"Person","is_principal":true})
                .to_string(),
        );
        write(
            "chronicle/20260309/phone/070000_300/audio.jsonl",
            json!({"start":"00:00:01","speaker":1,"sentence_id":1,
                "text":"好的,那我星期五把合同寄给你。金曜日に新しい版を出します。"})
            .to_string(),
        );
        write(
            "chronicle/20260309/phone/070000_300/talents/speaker_labels.json",
            json!({"labels":[{"sentence_id":1,"speaker":"jordan","method":"user_confirmed"}]})
                .to_string(),
        );
        // A short aside and words nobody said are left out, as in any language.
        let story = "你说“我星期五把合同寄给你”，还说“好的”和“我们下个月再讨论预算”。\
                     あなたは「金曜日に新しい版を出します」と言った。";
        write(
            "facets/work/activities/20260309.jsonl",
            json!({"id":"call","activity":"meeting","stream":"phone",
                "segments":["070000_300"],"story":{"body":story}})
            .to_string()
                + "\n",
        );
        let quotes: Vec<String> = said_on_day(
            root.path(),
            &["work".to_owned()],
            "20260309",
            crate::transcript::voice_names(root.path()).as_ref(),
        )
        .into_iter()
        .map(|said| said.quote)
        .collect();
        assert_eq!(
            quotes,
            ["我星期五把合同寄给你", "金曜日に新しい版を出します"]
        );
    }

    #[test]
    fn said_keeps_only_the_owners_voice_backed_quotes() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let write = |path: &str, text: String| {
            let p = root.path().join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        write(
            "config/journal.json",
            json!({"identity":{"name":"Jordan Rivers","region":"US"}}).to_string(),
        );
        write(
            "entities/jordan/entity.json",
            json!({"id":"jordan","name":"Jordan Rivers","type":"Person","is_principal":true})
                .to_string(),
        );
        write(
            "entities/pat/entity.json",
            json!({"id":"pat","name":"Pat","type":"Person"}).to_string(),
        );

        let path = root.path().join("facets/work/activities/20260309.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let rows = [
            json!({
                "id":"meeting_1",
                "activity":"meeting",
                "stream":"phone",
                "segments":["090000_300","100000_300"],
                "story":{"body":"You said \"I will get you the deck by friday\" and \"never quote these deleted words\"."}
            }),
            json!({
                "id":"gone",
                "activity":"meeting",
                "segments":["100000_300"],
                "story":{"body":"You said \"never shown anywhere at all\"."}
            }),
            json!({
                "id":"meeting_pat",
                "activity":"meeting",
                "stream":"default",
                "segments":["110000_300"],
                "story":{"body":"Pat stated \"we can book the room later\"."}
            }),
            json!({
                "id":"chat_1",
                "activity":"chat",
                "stream":"default",
                "segments":["130000_300"],
                "story":{"body":"You typed \"we should meet tomorrow morning\"."}
            }),
            json!({
                "id":"ambiguous",
                "stream":"phone",
                "segments":["120000_300"],
                "story":{"body":"You said \"we can revisit this next month\"."}
            }),
            json!({
                "id":"uncorrected",
                "stream":"phone",
                "segments":["090000_300"],
                "story":{"body":"You said \"the original words were corrected away\"."}
            }),
        ];
        fs::write(
            &path,
            rows.iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>(),
        )
        .unwrap();

        let day_dir = root.path().join("chronicle/20260309");
        fs::create_dir_all(day_dir.join("phone/090000_300")).unwrap();
        fs::create_dir_all(day_dir.join("default/110000_300")).unwrap();
        // The same key under another stream does not keep a stream-bound record.
        fs::create_dir_all(day_dir.join("default/100000_300")).unwrap();
        let mut bound: Map<String, Value> =
            serde_json::from_value(json!({"stream":"phone","segments":["100000_300"]})).unwrap();
        assert!(!keeps_a_segment(root.path(), "20260309", &bound));
        bound.remove("stream");
        assert!(keeps_a_segment(root.path(), "20260309", &bound));
        // A deleted segment leaves its directory behind as a tombstone.
        fs::write(day_dir.join("default/100000_300/tombstone.json"), "{}").unwrap();
        assert!(!keeps_a_segment(root.path(), "20260309", &bound));

        write(
            "chronicle/20260309/phone/090000_300/audio.jsonl",
            r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"the original words were corrected away","corrected":"Before leaving, I will get you the deck by friday; please check with Pat."}"#
                .into(),
        );
        write(
            "chronicle/20260309/phone/090000_300/talents/speaker_labels.json",
            json!({"labels":[{"sentence_id":1,"speaker":"jordan","method":"user_confirmed"}]})
                .to_string(),
        );

        write(
            "chronicle/20260309/default/110000_300/audio.jsonl",
            r#"{"start":"00:00:01","speaker":2,"sentence_id":1,"text":"we can book the room later"}"#
                .into(),
        );
        write(
            "chronicle/20260309/default/110000_300/talents/speaker_labels.json",
            json!({"labels":[{"sentence_id":1,"speaker":"pat","method":"acoustic"}]}).to_string(),
        );
        for (segment, text) in [
            ("phone/100000_300", "never quote these deleted words"),
            ("phone/120000_300", "we can revisit this next month"),
        ] {
            let rows = if segment.ends_with("120000_300") {
                2
            } else {
                1
            };
            write(
                &format!("chronicle/20260309/{segment}/audio.jsonl"),
                (1..=rows)
                    .map(|id| json!({"sentence_id":id,"speaker":1,"text":text}).to_string() + "\n")
                    .collect(),
            );
            write(
                &format!("chronicle/20260309/{segment}/talents/speaker_labels.json"),
                json!({"labels":(1..=rows).map(|id| json!({"sentence_id":id,"speaker":"jordan","method":"user_confirmed"})).collect::<Vec<_>>()}).to_string(),
            );
        }
        write(
            "chronicle/20260309/phone/100000_300/tombstone.json",
            "{}".into(),
        );
        write(
            "chronicle/20260309/default/130000_300/screen.jsonl",
            json!({"text":"we should meet tomorrow morning"}).to_string(),
        );
        write(
            "chronicle/20260309/default/130000_300/talents/speaker_labels.json",
            json!({"labels":[{"sentence_id":1,"speaker":"jordan","method":"user_confirmed"}]})
                .to_string(),
        );

        let said = said_on_day(
            root.path(),
            &["work".to_owned()],
            "20260309",
            crate::transcript::voice_names(root.path()).as_ref(),
        );
        assert_eq!(said.len(), 1);
        assert_eq!(said[0].quote, "I will get you the deck by friday");
        assert_eq!(said[0].day, "20260309");
        assert_eq!(said[0].facet, "work");
        assert_eq!(said[0].record_id, "meeting_1");
        assert_eq!(
            said_uri(&said[0]),
            "sol://facets/work/activities/20260309#meeting_1"
        );
        assert!(
            said_on_day(
                root.path(),
                &["work".to_owned()],
                "20260310",
                crate::transcript::voice_names(root.path()).as_ref(),
            )
            .is_empty()
        );

        let quotes = [
            "I will get you the deck by friday",
            "another distinct sentence for the week",
            "a third sentence about the conversation",
            "this fourth sentence exceeds the daily cap",
        ];
        write(
            "chronicle/20260309/phone/090000_300/audio.jsonl",
            quotes
                .iter()
                .enumerate()
                .map(|(i, text)| {
                    json!({"sentence_id":i+1,"speaker":1,"text":text}).to_string() + "\n"
                })
                .collect(),
        );
        write(
            "chronicle/20260309/phone/090000_300/talents/speaker_labels.json",
            json!({"labels":(1..=4).map(|id| json!({"sentence_id":id,"speaker":"jordan","method":"user_confirmed"})).collect::<Vec<_>>()}).to_string(),
        );
        let body = std::iter::once(quotes[0])
            .chain(quotes)
            .map(|quote| format!("\"{quote}\""))
            .collect::<Vec<_>>()
            .join(" ");
        fs::write(&path, json!({"id":"meeting_1","stream":"phone","segments":["090000_300"],"story":{"body":body}}).to_string() + "\n").unwrap();
        let said = said_on_day(
            root.path(),
            &["work".to_owned()],
            "20260309",
            crate::transcript::voice_names(root.path()).as_ref(),
        );
        assert_eq!(
            said.iter()
                .map(|row| row.quote.as_str())
                .collect::<Vec<_>>(),
            quotes[..3]
        );
    }

    #[test]
    fn said_source_spans_preserve_utf8_and_reject_ambiguity_or_cut_words() {
        let line = "Before this, café plans stay open; after that, a different thought.".to_owned();
        assert_eq!(
            matched_owner_span("café plans stay open", std::slice::from_ref(&line)),
            Some("café plans stay open")
        );
        assert_eq!(
            matched_owner_span("café plans stay open", &[line.clone(), line]),
            None
        );
        assert_eq!(
            matched_owner_span("and then and", &["and then and then and".into()]),
            None
        );
        assert_eq!(
            matched_owner_span("go with blue", &["logo with blueprint".into()]),
            None
        );
        assert_eq!(
            matched_owner_span(
                "a missing exact phrase",
                &["something else was said".into()]
            ),
            None
        );
    }

    #[test]
    fn said_renders_the_quote_and_never_the_action() {
        let mut state = WeeklyReflectionState {
            publication: Default::default(),
            start_day: "20260308".to_owned(),
            end_day: "20260314".to_owned(),
            today: jiff::civil::date(2026, 3, 16),
            generated_at: "2026-03-15T18:00:00Z".to_owned(),
            day_reports: vec![],
            slots: vec![],
            all_candidates: vec![],
            said: vec![Said {
                speech_file: "20260309/mic/090000_300/audio.jsonl".into(),
                sentence_id: 1,
                day: "20260309".to_owned(),
                facet: "work".to_owned(),
                record_id: "meeting_1".to_owned(),
                quote: "I'll get you the deck by friday".to_owned(),
            }],
            has_experiences: false,
            kept: None,
        };

        let (md, doc) = assemble_reflection(&state, "none", None, &[]).unwrap();
        assert_eq!(
            md,
            "said by you\n\nmonday, march 9\n\"I'll get you the deck by friday\"\n[source](sol://facets/work/activities/20260309#meeting_1)\n"
        );
        let mut two = state.clone();
        two.said.push(Said {
            quote: "let's go with blue then".to_owned(),
            ..state.said[0].clone()
        });
        let (md_two, doc_two) = assemble_reflection(&two, "none", None, &[]).unwrap();
        // One heading per day, with that day's quotes under it.
        assert_eq!(md_two.matches("monday, march 9").count(), 1);
        assert!(md_two.ends_with("#meeting_1)\n\"let's go with blue then\"\n[source](sol://facets/work/activities/20260309#meeting_1)\n"));
        let doc_two: Value = serde_json::from_str(&doc_two).unwrap();
        assert_eq!(doc_two["said"][1]["id"], "s-20260309-1");
        assert_ne!(doc_two["said"][0]["key"], doc_two["said"][1]["key"]);
        let doc: Value = serde_json::from_str(&doc).unwrap();
        assert_eq!(doc["version"], 1);
        assert_eq!(doc["intro"], json!([]));
        let entry = &doc["said"][0];
        assert_eq!(entry["id"], "s-20260309-0");
        assert_eq!(
            entry["source"]["speech_file"],
            "20260309/mic/090000_300/audio.jsonl"
        );
        assert_eq!(entry["source"]["sentence_id"], 1);
        assert_eq!(entry["quote"], "I'll get you the deck by friday");
        assert_eq!(entry["source"]["kind"], "activity");
        assert_eq!(
            entry["source"]["uri"],
            "sol://facets/work/activities/20260309#meeting_1"
        );
        assert_eq!(entry["key"], compute_said_key(&state.said[0]));
        assert!(entry.get("action").is_none());

        let memory = Candidate {
            day: "20260308".to_owned(),
            position: 0,
            text: "A memory".to_owned(),
            placeholder: false,
            word_count: 2,
        };
        let (md, _) = assemble_reflection(
            &state,
            "model",
            Some("model"),
            std::slice::from_ref(&memory),
        )
        .unwrap();
        assert!(md.starts_with("your week, a memory from one day.\n\nsunday, march 8\nA memory\n[source](sol://chronicle/20260308/talents/morning_briefing)\n\nsaid by you\n\nmonday, march 9\n"));

        state.said.clear();
        let (md, doc) = assemble_reflection(&state, "none", None, &[]).unwrap();
        assert_eq!(md, "nothing from this week is on this page.\n");
        assert_eq!(
            serde_json::from_str::<Value>(&doc).unwrap()["said"],
            json!([])
        );
    }

    #[test]
    fn test_write_page() {
        let journal = tempdir().unwrap();
        write_denver_journal_config(journal.path());
        let target_dir = journal.path().join("reflections/weekly");
        fs::create_dir_all(&target_dir).unwrap();

        let json_path = target_dir.join("20260308.json");
        fs::write(&json_path, "pre-existing json").unwrap();
        let md_dir = target_dir.join("20260308.md");
        fs::create_dir(&md_dir).unwrap();

        let err1 = write_page(journal.path(), "20260308", "new md", "new json");
        assert!(err1.is_err());
        assert_eq!(fs::read_to_string(&json_path).unwrap(), "pre-existing json");

        fs::remove_dir(&md_dir).unwrap();

        fs::remove_file(&json_path).unwrap();
        fs::create_dir(&json_path).unwrap();

        let err2 = write_page(journal.path(), "20260308", "new md content\n", "new json");
        assert!(err2.is_err());
        assert!(!target_dir.join("20260308.md").exists());
    }

    #[test]
    fn test_fixture_journal_assembly_and_byte_equality() {
        let _guard = pin_stage_now("2026-03-15T18:00:00Z");
        let fixture_journal = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("workspace root")
            .join("tests/fixtures/journal");

        fn copy_tree(src: &Path, dst: &Path) {
            fs::create_dir_all(dst).unwrap();
            for item in fs::read_dir(src).unwrap() {
                let item = item.unwrap();
                let path = dst.join(item.file_name());
                if item.file_type().unwrap().is_dir() {
                    copy_tree(&item.path(), &path);
                } else {
                    fs::copy(item.path(), path).unwrap();
                }
            }
        }
        let local = tempdir().unwrap();
        write_denver_journal_config(local.path());
        for day in 20260308..=20260314 {
            let rel = format!("chronicle/{day}");
            if fixture_journal.join(&rel).exists() {
                copy_tree(&fixture_journal.join(&rel), &local.path().join(rel));
            }
        }
        let context = ExecutionContext {
            journal: local.path().to_owned(),
        };
        let mut prepared = PreparedTalent::new(
            "weekly_reflection".to_owned(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("day".to_owned(), Value::String("20260308".to_owned())),
                ("today".to_owned(), Value::String("20260316".to_owned())),
                ("provider".to_owned(), Value::String("google".to_owned())),
                (
                    "model".to_owned(),
                    Value::String("gemini-custom-flash-test".to_owned()),
                ),
            ]),
        );

        let pre_state = build(&mut prepared, &context).expect("build against fixtures journal");
        let PrePostState::WeeklyReflection(ref state) = pre_state else {
            panic!("expected weekly reflection pre state");
        };

        assert_eq!(state.slots.len(), 3);
        assert_eq!(state.day_reports.len(), 7);

        let parsed = ParsedOutput::Json(json!({
            "S00": "M000",
            "S01": "M001",
            "S02": "M002",
        }));

        let plan = commit(parsed, &prepared, &pre_state).expect("commit against fixtures journal");
        let CommitPlan::Write(WriteIntent::WeeklyReflection {
            start,
            markdown,
            document,
            ..
        }) = plan
        else {
            panic!("expected Write plan");
        };
        assert_eq!(start, "20260308");

        let fixture_md_path = fixture_journal.join("reflections/weekly/20260308.md");
        let fixture_json_path = fixture_journal.join("reflections/weekly/20260308.json");

        let loaded_md = fs::read_to_string(&fixture_md_path).unwrap();
        let loaded_json = fs::read_to_string(&fixture_json_path).unwrap();

        assert_eq!(&*markdown, loaded_md);
        assert_eq!(document, loaded_json);
    }

    fn test_fixture(
        day: &str,
        bullets: &[&str],
        with_segments: bool,
    ) -> (
        tempfile::TempDir,
        crate::prepare::RuntimePaths,
        ExecutionContext,
    ) {
        let root = tempfile::tempdir().unwrap();
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        fs::create_dir_all(&talent_root).unwrap();
        fs::create_dir_all(&apps_root).unwrap();
        fs::create_dir_all(&templates_dir).unwrap();

        fs::write(
            talent_root.join("weekly_reflection.md"),
            r#"{
  "type": "generate", "max_output_tokens": 1024,
  "schedule": "weekly",
  "hook": {
    "pre": "weekly_reflection",
    "post": "weekly_reflection"
  }
}
Weekly prompt
"#,
        )
        .unwrap();

        let paths = crate::prepare::RuntimePaths {
            talent_root,
            apps_root,
            templates_dir,
        };
        let journal = root.path().join("journal");
        let context = ExecutionContext {
            journal: journal.clone(),
        };
        fs::create_dir_all(&journal).unwrap();
        write_denver_journal_config(&journal);

        let day_dir = journal.join("chronicle").join(day);
        if with_segments {
            fs::create_dir_all(day_dir.join("default/080000_300")).unwrap();
        }
        if !bullets.is_empty() {
            fs::create_dir_all(day_dir.join("talents")).unwrap();
            let doc = serde_json::json!({
                "version": 1,
                "generated_at": "2026-03-09T07:00:00-06:00",
                "today": {
                    "date": day,
                    "events": [],
                    "reminders": [],
                    "schedule_summary": "Quiet day."
                },
                "yesterday": bullets,
            });
            fs::write(
                day_dir.join("talents/morning_briefing.json"),
                serde_json::to_string(&doc).unwrap(),
            )
            .unwrap();
        }

        (root, paths, context)
    }

    #[test]
    fn cancellation_before_publication_prevents_commit_and_unavailable() {
        use solstone_core_generate::{Cancellation, GenerateResponse, GeneratedResponse};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Condvar, Mutex};

        let _guard = pin_stage_now("2026-03-15T18:00:00Z");
        let (_root, paths, context) =
            test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

        let arrived = Arc::new((Mutex::new(false), Condvar::new()));
        let release = Arc::new((Mutex::new(false), Condvar::new()));
        let cancel = Arc::new(AtomicBool::new(false));

        let arrived_clone = Arc::clone(&arrived);
        let release_clone = Arc::clone(&release);

        let make_response = || {
            GenerateResponse::Generated(Box::new(GeneratedResponse {
                id: None,
                text: r#"{"selections":{"S00":"M000"}}"#.to_owned(),
                model: "gemini".to_owned(),
                finish_reason: "stop".to_owned(),
                usage: serde_json::json!({}),
                thinking: None,
                schema_validation: None,
                input_budget: None,
                request_budget: None,
                inference: None,
                hints_applied: Vec::new(),
            }))
        };

        let executor = {
            let arrived = arrived_clone;
            let release = release_clone;
            move |_req: &solstone_core_generate::GenerateRequest| {
                {
                    let (lock, cvar) = &*arrived;
                    let mut flag = lock.lock().unwrap();
                    *flag = true;
                    cvar.notify_all();
                }
                {
                    let (lock, cvar) = &*release;
                    let mut flag = lock.lock().unwrap();
                    while !*flag {
                        flag = cvar.wait(flag).unwrap();
                    }
                }
                Ok(make_response())
            }
        };

        let cancel_for_thread = Arc::clone(&cancel);
        let paths_ref = &paths;
        let context_ref = &context;
        let (outcome, _out) = std::thread::scope(|s| {
            let handle = s.spawn(move || {
                let cancel_fn = move || cancel_for_thread.load(Ordering::SeqCst);
                let cancellation = Cancellation::from_fn(&cancel_fn);
                let mut out = Vec::new();
                let outcome = crate::execute_request(
                    serde_json::json!({
                        "name": "weekly_reflection",
                        "day": "20260308",
                        "today": "20260316",
                    })
                    .as_object()
                    .unwrap()
                    .clone(),
                    paths_ref,
                    context_ref,
                    &executor,
                    &mut out,
                    &cancellation,
                );
                (outcome, out)
            });

            // Wait for executor to reach generation
            {
                let (lock, cvar) = &*arrived;
                let mut flag = lock.lock().unwrap();
                while !*flag {
                    flag = cvar.wait(flag).unwrap();
                }
            }

            // Set cancel flag then release the executor
            cancel.store(true, Ordering::SeqCst);
            {
                let (lock, cvar) = &*release;
                let mut flag = lock.lock().unwrap();
                *flag = true;
                cvar.notify_all();
            }

            handle.join().unwrap()
        });

        assert!(matches!(outcome, RuntimeOutcome::Cancelled), "{outcome:?}");

        let md_path = context.journal.join("reflections/weekly/20260308.md");
        let json_path = context.journal.join("reflections/weekly/20260308.json");
        assert!(!md_path.exists());
        assert!(!json_path.exists());

        // Same fixture with Cancellation::never() publishes as today
        let regular_executor =
            move |_req: &solstone_core_generate::GenerateRequest| Ok(make_response());
        let mut normal_out = Vec::new();
        let outcome = crate::execute_request(
            serde_json::json!({
                "name": "weekly_reflection",
                "day": "20260308",
                "today": "20260316",
            })
            .as_object()
            .unwrap()
            .clone(),
            &paths,
            &context,
            &regular_executor,
            &mut normal_out,
            &Cancellation::never(),
        );

        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        assert!(md_path.exists());
        assert!(json_path.exists());
        let doc: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
        assert_eq!(doc["selection"]["status"], "model");
    }

    #[cfg(all(test, feature = "full-tests"))]
    mod full_tests {
        use super::*;
        #[cfg(unix)]
        use crate::test_support::refused_response_value;
        use crate::test_support::{generated_response_value, sequenced_one_shot_stub};
        use crate::{OneShotClient, execute_request};
        use serde_json::json;
        use std::fs;
        use std::path::{Path, PathBuf};

        fn parse_events(output: &[u8]) -> Vec<Value> {
            String::from_utf8_lossy(output)
                .lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .collect()
        }

        fn stub_invocation_count(stub: &Path) -> usize {
            let count_file = PathBuf::from(format!("{}.count", stub.display()));
            fs::read_to_string(count_file)
                .map(|s| s.trim().parse::<usize>().unwrap_or(0))
                .unwrap_or(0)
        }

        #[test]
        fn cancelled_zero_slots_preserves_absence_and_uncancelled_twin_publishes() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            for cancel in [true, false] {
                let (_root, paths, context) = test_fixture("20260308", &[], false);
                let generate = |_: &solstone_core_generate::GenerateRequest| -> Result<
                    solstone_core_generate::GenerateResponse,
                    solstone_core_generate::ClientError,
                > {
                    panic!("zero slots must not call Generate");
                };
                let cancelled = || cancel;
                let outcome = execute_request(
                    json!({"name":"weekly_reflection","day":"20260308","today":"20260316"})
                        .as_object()
                        .unwrap()
                        .clone(),
                    &paths,
                    &context,
                    &generate,
                    &mut Vec::new(),
                    &solstone_core_generate::Cancellation::from_fn(&cancelled),
                );
                let markdown = context.journal.join("reflections/weekly/20260308.md");
                let document = context.journal.join("reflections/weekly/20260308.json");
                if cancel {
                    assert!(matches!(outcome, RuntimeOutcome::Cancelled), "{outcome:?}");
                    assert!(!markdown.exists() && !document.exists());
                } else {
                    assert!(
                        matches!(outcome, RuntimeOutcome::Finished { .. }),
                        "{outcome:?}"
                    );
                    assert!(markdown.is_file() && document.is_file());
                    let value: Value =
                        serde_json::from_slice(&fs::read(document).unwrap()).unwrap();
                    assert_eq!(value["selection"]["status"], "none");
                }
            }
        }

        #[test]
        fn test_full_zero_slots_no_segments() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) = test_fixture("20260308", &[], false);

            let stub = sequenced_one_shot_stub(root.path(), &[]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 0);

            let events = parse_events(&output);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e["event"] == "unavailable_selection")
                    .count(),
                0
            );

            let md_path = context.journal.join("reflections/weekly/20260308.md");
            let json_path = context.journal.join("reflections/weekly/20260308.json");
            assert_eq!(
                fs::read_to_string(&md_path).unwrap(),
                "nothing from this week is on this page.\n"
            );
            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "none");
            assert!(doc["selection"]["model"].is_null());
            assert!(doc["intro"].as_array().unwrap().is_empty());
            assert!(doc["memories"].as_array().unwrap().is_empty());
            assert_eq!(doc["days"].as_array().unwrap().len(), 7);
        }

        #[test]
        fn test_full_zero_slots_segments_no_briefing() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) = test_fixture("20260308", &[], false);

            // Create segments on 20260308..=20260314, but no briefing files
            for d in [
                "20260308", "20260309", "20260310", "20260311", "20260312", "20260313", "20260314",
            ] {
                fs::create_dir_all(
                    context
                        .journal
                        .join("chronicle")
                        .join(d)
                        .join("default/080000_300"),
                )
                .unwrap();
            }

            let stub = sequenced_one_shot_stub(root.path(), &[]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 0);

            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "none");
            assert!(doc["intro"].as_array().unwrap().is_empty());
            assert!(doc["memories"].as_array().unwrap().is_empty());
            let days = doc["days"].as_array().unwrap();
            assert_eq!(days.len(), 7);
            for day in days {
                assert_eq!(day["state"], "not_ready");
            }
        }

        #[test]
        fn test_full_no_segments_usable_yesterday_bullet() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) = test_fixture("20260308", &["Usable bullet text."], false);

            let stub = sequenced_one_shot_stub(root.path(), &[]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 0);

            let md_path = context.journal.join("reflections/weekly/20260308.md");
            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let md = fs::read_to_string(&md_path).unwrap();
            let json_str = fs::read_to_string(&json_path).unwrap();

            assert!(!md.contains("Usable bullet text."));
            assert!(!json_str.contains("Usable bullet text."));

            let doc: Value = serde_json::from_str(&json_str).unwrap();
            assert_eq!(doc["selection"]["status"], "none");
            assert!(doc["intro"].as_array().unwrap().is_empty());
            assert!(doc["memories"].as_array().unwrap().is_empty());
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_schema_invalid_twice() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

            let stub = sequenced_one_shot_stub(
                root.path(),
                &[
                    generated_response_value(
                        "bad json 1",
                        json!({"valid": false, "errors": ["err1"]}),
                    ),
                    generated_response_value(
                        "bad json 2",
                        json!({"valid": false, "errors": ["err2"]}),
                    ),
                ],
            );
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 2);

            let events = parse_events(&output);
            let unavail: Vec<_> = events
                .iter()
                .filter(|e| e["event"] == "unavailable_selection")
                .collect();
            assert_eq!(unavail.len(), 1);
            assert_eq!(unavail[0]["trigger"], "schema_exhausted");

            let md_path = context.journal.join("reflections/weekly/20260308.md");
            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let md = fs::read_to_string(&md_path).unwrap();
            assert!(md.contains("Alpha memory."));

            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "fallback");
            assert_eq!(doc["selection"]["model"], "google/gemini");
            assert_eq!(doc["memories"].as_array().unwrap().len(), 1);
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_refusal_context_budget_exceeded() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

            let stub = sequenced_one_shot_stub(
                root.path(),
                &[refused_response_value(
                    Some("context_budget_exceeded"),
                    false,
                    true,
                    "google",
                    "context budget exceeded",
                )],
            );
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 1);

            let events = parse_events(&output);
            let unavail: Vec<_> = events
                .iter()
                .filter(|e| e["event"] == "unavailable_selection")
                .collect();
            assert_eq!(unavail.len(), 1);
            assert_eq!(unavail[0]["trigger"], "refused:context_budget_exceeded");

            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "fallback");
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_refusal_incomplete_json_length_twice() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

            let stub = sequenced_one_shot_stub(
                root.path(),
                &[
                    refused_response_value(
                        Some("incomplete_json_length"),
                        true,
                        true,
                        "google",
                        "cut off 1",
                    ),
                    refused_response_value(
                        Some("incomplete_json_length"),
                        true,
                        true,
                        "google",
                        "cut off 2",
                    ),
                ],
            );
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 2);

            let events = parse_events(&output);
            let unavail: Vec<_> = events
                .iter()
                .filter(|e| e["event"] == "unavailable_selection")
                .collect();
            assert_eq!(unavail.len(), 1);
            assert_eq!(unavail[0]["trigger"], "refused:incomplete_json_length");

            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "fallback");
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_transport_error() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

            let stub = sequenced_one_shot_stub(root.path(), &[]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 1);

            let events = parse_events(&output);
            let unavail: Vec<_> = events
                .iter()
                .filter(|e| e["event"] == "unavailable_selection")
                .collect();
            assert_eq!(unavail.len(), 1);
            assert_eq!(unavail[0]["trigger"], "transport");

            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "fallback");
            assert_eq!(doc["selection"]["model"], "google/gemini");
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_clipped_budget_two_candidates() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta memory."], true);

            let mut resp =
                generated_response_value(r#"{"selections":{"S00":"M001"}}"#, Value::Null);
            resp["input_budget"] = json!({"clipped": true});
            let stub = sequenced_one_shot_stub(root.path(), &[resp]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 1);

            let events = parse_events(&output);
            let unavail: Vec<_> = events
                .iter()
                .filter(|e| e["event"] == "unavailable_selection")
                .collect();
            assert_eq!(unavail.len(), 1);
            assert_eq!(unavail[0]["trigger"], "clipped");

            let md_path = context.journal.join("reflections/weekly/20260308.md");
            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let md = fs::read_to_string(&md_path).unwrap();
            assert!(!md.contains("selections"));
            assert!(md.contains("Alpha memory."));

            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "fallback");
            assert_eq!(doc["memories"][0]["text"], "Alpha memory.");
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_valid_unclipped_selection_non_first() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta memory."], true);

            let resp = generated_response_value(r#"{"selections":{"S00":"M001"}}"#, Value::Null);
            let stub = sequenced_one_shot_stub(root.path(), &[resp]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 1);

            let events = parse_events(&output);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e["event"] == "unavailable_selection")
                    .count(),
                0
            );
            assert!(
                events
                    .iter()
                    .find(|e| e["event"] == "finish" && e.get("day").is_some())
                    .is_none()
            );

            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "model");
            assert_eq!(doc["memories"][0]["text"], "Beta memory.");
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_parse_failure_null_schema_validation() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

            let stub = sequenced_one_shot_stub(
                root.path(),
                &[generated_response_value(
                    "not valid json at all",
                    Value::Null,
                )],
            );
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
                &paths,
                &context,
                &generate,
                &mut output,
                &solstone_core_generate::Cancellation::never(),
            );

            assert!(
                matches!(outcome, RuntimeOutcome::StageFailed(_)),
                "{outcome:?}"
            );
            assert!(
                !context
                    .journal
                    .join("reflections/weekly/20260308.md")
                    .exists()
            );
            assert!(
                !context
                    .journal
                    .join("reflections/weekly/20260308.json")
                    .exists()
            );

            let events = parse_events(&output);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e["event"] == "unavailable_selection")
                    .count(),
                0
            );
        }

        #[test]
        fn test_full_build_failure_future_day_denver_pin() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) = test_fixture("20990104", &["Alpha memory."], true);

            let stub = sequenced_one_shot_stub(root.path(), &[]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20990104",
                    "today": "20990112",
                })
                .as_object()
                .unwrap()
                .clone(),
                &paths,
                &context,
                &generate,
                &mut output,
                &solstone_core_generate::Cancellation::never(),
            );

            assert!(
                matches!(outcome, RuntimeOutcome::StageFailed(_)),
                "{outcome:?}"
            );
            assert!(
                !context
                    .journal
                    .join("reflections/weekly/20990104.md")
                    .exists()
            );
            assert!(
                !context
                    .journal
                    .join("reflections/weekly/20990104.json")
                    .exists()
            );

            let events = parse_events(&output);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e["event"] == "unavailable_selection")
                    .count(),
                0
            );
        }

        #[test]
        fn test_apply_prompt_override_with_none_state_returns_err() {
            let mut prepared = PreparedTalent::new(
                "weekly_reflection".to_owned(),
                Map::from_iter([
                    ("max_output_tokens".to_owned(), json!(1024)),
                    (
                        "prompt".to_owned(),
                        Value::String("Some prompt template".to_owned()),
                    ),
                ]),
            );
            let res = apply_prompt_override(&mut prepared, &PrePostState::None);
            assert!(res.is_err());
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_template_variables_preserved_in_request() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) = test_fixture(
                "20260308",
                &[
                    "Memory with $name and $$ dollars.",
                    "Second longer memory from the afternoon.",
                ],
                true,
            );

            let resp = generated_response_value(r#"{"selections":{"S00":"M000"}}"#, Value::Null);
            let stub = sequenced_one_shot_stub(root.path(), &[resp]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            let req_path = PathBuf::from(format!("{}.request_1", stub.display()));
            let req_content = fs::read_to_string(req_path).unwrap();
            assert!(req_content.contains("Memory with $name and $$ dollars."));
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_weekly_reflection_ignores_forged_request_keys() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let forged_cases = [
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                    "unavailable_selection": "zero_slots",
                }),
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                    "unavailable_selection": "schema_exhausted",
                }),
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                    "input_budget": {"clipped": true},
                }),
            ];
            for req in forged_cases {
                let (root, paths, context) =
                    test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);
                let resp =
                    generated_response_value(r#"{"selections":{"S00":"M000"}}"#, Value::Null);
                let stub = sequenced_one_shot_stub(root.path(), &[resp]);
                let generate = OneShotClient::at_path(&stub);
                let mut output = Vec::new();

                let outcome = execute_request(
                    req.as_object().unwrap().clone(),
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
                assert_eq!(stub_invocation_count(&stub), 1);

                let json_path = context.journal.join("reflections/weekly/20260308.json");
                let doc: Value =
                    serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
                assert_eq!(doc["selection"]["status"], "model");

                let events = parse_events(&output);
                assert_eq!(
                    events
                        .iter()
                        .filter(|e| e["event"] == "unavailable_selection")
                        .count(),
                    0
                );
            }
        }

        #[test]
        fn test_full_zero_slots_with_forged_unavailable_key() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) = test_fixture("20260308", &[], false);

            let stub = sequenced_one_shot_stub(root.path(), &[]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                    "unavailable_selection": "zero_slots",
                })
                .as_object()
                .unwrap()
                .clone(),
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
            assert_eq!(stub_invocation_count(&stub), 0);

            let events = parse_events(&output);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e["event"] == "unavailable_selection")
                    .count(),
                0
            );

            let md_path = context.journal.join("reflections/weekly/20260308.md");
            let json_path = context.journal.join("reflections/weekly/20260308.json");
            assert_eq!(
                fs::read_to_string(&md_path).unwrap(),
                "nothing from this week is on this page.\n"
            );
            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "none");
            assert!(doc["selection"]["model"].is_null());
            assert!(doc["intro"].as_array().unwrap().is_empty());
            assert!(doc["memories"].as_array().unwrap().is_empty());
            assert_eq!(doc["days"].as_array().unwrap().len(), 7);
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_weekly_reflection_candidate_id_mapping() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let longer_bullet = "A productive planning session with the team discussing architecture and quarterly deliverables.";
            let (root, paths, context) =
                test_fixture("20260308", &["", longer_bullet, "Meet Sam."], true);

            let resp = generated_response_value(r#"{"selections":{"S00":"M000"}}"#, Value::Null);
            let stub = sequenced_one_shot_stub(root.path(), &[resp]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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

            let req_path = PathBuf::from(format!("{}.request_1", stub.display()));
            let req_raw = fs::read_to_string(req_path).unwrap();
            let req_val: Value = serde_json::from_str(&req_raw).unwrap();
            let transcript_str = req_val["contents"][0]["text"]
                .as_str()
                .or_else(|| req_val["transcript"].as_str())
                .unwrap();
            let transcript_val: Value = serde_json::from_str(transcript_str).unwrap();

            assert_eq!(transcript_val["memories"][0]["id"], "M000");
            assert_eq!(transcript_val["memories"][0]["text"], "Meet Sam.");
            assert_eq!(transcript_val["memories"][1]["id"], "M001");
            assert_eq!(transcript_val["memories"][1]["text"], longer_bullet);

            let json_path = context.journal.join("reflections/weekly/20260308.json");
            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["memories"][0]["id"], "m-20260308-2");
            assert_eq!(doc["memories"][0]["text"], "Meet Sam.");

            let day_entry = doc["days"]
                .as_array()
                .unwrap()
                .iter()
                .find(|d| d["day"] == "20260308")
                .unwrap();
            assert_eq!(day_entry["memory_id"], "m-20260308-2");
        }

        // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
        #[cfg(unix)]
        #[test]
        fn test_full_weekly_reflection_placeholder_only_slot() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let placeholder_bullet = "speaker 1 arrived early";
            let (root, paths, context) = test_fixture(
                "20260308",
                &[
                    placeholder_bullet,
                    "speaker 2 left much later in the afternoon",
                ],
                true,
            );

            let resp = generated_response_value(r#"{"selections":{"S00":"M000"}}"#, Value::Null);
            let stub = sequenced_one_shot_stub(root.path(), &[resp]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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

            let req_path = PathBuf::from(format!("{}.request_1", stub.display()));
            let req_raw = fs::read_to_string(req_path).unwrap();
            let req_val: Value = serde_json::from_str(&req_raw).unwrap();
            let transcript_str = req_val["contents"][0]["text"]
                .as_str()
                .or_else(|| req_val["transcript"].as_str())
                .unwrap();
            let transcript_val: Value = serde_json::from_str(transcript_str).unwrap();

            assert_eq!(transcript_val["slots"][0]["placeholder_only"], true);
            assert_eq!(transcript_val["memories"][0]["text"], placeholder_bullet);

            let md_path = context.journal.join("reflections/weekly/20260308.md");
            let json_path = context.journal.join("reflections/weekly/20260308.json");
            assert!(
                fs::read_to_string(&md_path)
                    .unwrap()
                    .contains(placeholder_bullet)
            );

            let doc: Value =
                serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
            assert_eq!(doc["selection"]["status"], "model");
        }

        #[test]
        fn test_full_weekly_reflection_index_success() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            crate::writers::reset_index_warning_count();
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

            let resp = generated_response_value(r#"{"selections":{"S00":"M000"}}"#, Value::Null);
            let stub = sequenced_one_shot_stub(root.path(), &[resp]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();
            solstone_core_indexer_store::scan::scan_journal(&context.journal, false).unwrap();
            let lease = solstone_core_journal_io::hold_lock(
                solstone_core_indexer_store::db::db_path(&context.journal),
                Default::default(),
            )
            .unwrap();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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

            assert_eq!(
                solstone_core_indexer_store::todo::inspect(&context.journal)
                    .unwrap()
                    .keys,
                ["reflections/weekly/20260308.md"]
            );
            // A crash after the pair landed but before the finish event
            // must still return Finished without calling the model again.
            let pair = || {
                ["md", "json"].map(|suffix| {
                    fs::read(
                        context
                            .journal
                            .join(format!("reflections/weekly/20260308.{suffix}")),
                    )
                    .unwrap()
                })
            };
            let before = pair();
            let marker =
                solstone_core_journal_io::week_publication_path(&context.journal, "20260308");
            fs::write(
                &marker,
                serde_json::to_vec(&PublicationMarker {
                    markdown: digest(&before[0]),
                    document: digest(&before[1]),
                    previous_markdown: None,
                    previous_document: None,
                })
                .unwrap(),
            )
            .unwrap();
            let resumed = execute_request(
                json!({"name":"weekly_reflection","day":"20260308","week_target":"scheduled"})
                    .as_object()
                    .unwrap()
                    .clone(),
                &paths,
                &context,
                &generate,
                &mut output,
                &solstone_core_generate::Cancellation::never(),
            );
            assert!(
                matches!(resumed, RuntimeOutcome::Finished { usage: None, .. }),
                "{resumed:?}"
            );
            assert!(!marker.exists());
            assert_eq!(pair(), before);
            drop(lease);
            solstone_core_indexer_store::todo::drain(&context.journal, Default::default()).unwrap();
            let conn = solstone_core_indexer_store::db::open_index(&context.journal).unwrap();
            let mut stmt = conn
                .prepare("SELECT DISTINCT agent, day FROM chunks WHERE path = 'reflections/weekly/20260308.md'")
                .unwrap();
            let rows: Vec<(String, String)> = stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect();

            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].0, "reflection");
            assert_eq!(rows[0].1, "20260308");
            assert_eq!(crate::writers::index_warning_count(), 0);
            let check =
                solstone_core_indexer_store::scan::scan_journal(&context.journal, false).unwrap();
            assert_eq!((check.indexed, check.removed), (0, 0));
        }

        #[test]
        fn test_full_weekly_reflection_index_error_retains_output_and_warns() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            crate::writers::reset_index_warning_count();
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

            // Block directory creation by making indexer a regular file
            fs::write(context.journal.join("indexer"), b"not a directory").unwrap();

            let resp = generated_response_value(r#"{"selections":{"S00":"M000"}}"#, Value::Null);
            let stub = sequenced_one_shot_stub(root.path(), &[resp]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();

            let outcome = execute_request(
                json!({
                    "name": "weekly_reflection",
                    "day": "20260308",
                    "today": "20260316",
                })
                .as_object()
                .unwrap()
                .clone(),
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

            let md_path = context.journal.join("reflections/weekly/20260308.md");
            let json_path = context.journal.join("reflections/weekly/20260308.json");
            assert!(md_path.exists());
            assert!(json_path.exists());
            assert!(crate::writers::index_warning_count() >= 1);
        }

        #[cfg(unix)]
        #[test]
        fn test_full_experiences_only_week_skips_model_and_omits_empty_markdown() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Alpha memory.", "Beta longer memory."], true);

            let facet_dir = context.journal.join("facets/personal");
            fs::create_dir_all(facet_dir.join("experiences")).unwrap();
            fs::write(facet_dir.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();
            fs::write(
                facet_dir.join("experiences/20260308.jsonl"),
                json!({
                    "id": "exp_sun",
                    "primary_facet": "personal",
                    "anchor_day": "20260308",
                    "started_at": "2026-03-08T10:00:00",
                    "ended_at": "2026-03-08T12:00:00",
                    "hidden": false,
                    "title": "Coast drive",
                    "summary": "Drove up the coast road.",
                })
                .to_string(),
            )
            .unwrap();

            let stub = sequenced_one_shot_stub(root.path(), &[]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();
            let outcome = execute_request(
                json!({"name": "weekly_reflection", "day": "20260308", "today": "20260316"})
                    .as_object()
                    .unwrap()
                    .clone(),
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
            assert_eq!(
                stub_invocation_count(&stub),
                0,
                "no model call on experiences-only week"
            );

            let events = parse_events(&output);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e["event"] == "unavailable_selection")
                    .count(),
                0
            );
            let doc: Value = serde_json::from_str(
                &fs::read_to_string(context.journal.join("reflections/weekly/20260308.json"))
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(doc["selection"]["status"], "none");
            assert!(doc["memories"].as_array().unwrap().is_empty());

            let md =
                fs::read_to_string(context.journal.join("reflections/weekly/20260308.md")).unwrap();
            assert!(
                !md.contains("nothing from this week is on this page."),
                "must not write WeekEmpty when experiences exist: {md}"
            );
            assert!(
                !md.contains("Coast drive"),
                "must not duplicate mutable experience prose into weekly markdown: {md}"
            );
            assert!(
                md.is_empty(),
                "experiences-only week without said quotes leaves markdown empty: {md:?}"
            );
        }

        #[cfg(unix)]
        #[test]
        fn test_full_uncomposed_experience_does_not_suppress_daily_summary_slot() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            let (root, paths, context) =
                test_fixture("20260308", &["Single bullet fallback."], true);

            let facet_dir = context.journal.join("facets/personal");
            fs::create_dir_all(facet_dir.join("experiences")).unwrap();
            fs::write(facet_dir.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();
            fs::write(
                facet_dir.join("experiences/20260308.jsonl"),
                json!({
                    "id": "exp_blank",
                    "primary_facet": "personal",
                    "anchor_day": "20260308",
                    "started_at": "2026-03-08T10:00:00",
                    "ended_at": "2026-03-08T12:00:00",
                    "hidden": false,
                    "title": "  ",
                    "summary": "",
                })
                .to_string(),
            )
            .unwrap();

            let stub = sequenced_one_shot_stub(root.path(), &[]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();
            let outcome = execute_request(
                json!({"name": "weekly_reflection", "day": "20260308", "today": "20260316"})
                    .as_object()
                    .unwrap()
                    .clone(),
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
            assert_eq!(
                stub_invocation_count(&stub),
                0,
                "single candidate uses direct path"
            );
            let events = parse_events(&output);
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e["event"] == "unavailable_selection")
                    .count(),
                0
            );
            let doc: Value = serde_json::from_str(
                &fs::read_to_string(context.journal.join("reflections/weekly/20260308.json"))
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(doc["selection"]["status"], "direct");
            assert!(doc["selection"]["model"].is_null());
            assert_eq!(doc["memories"][0]["text"], "Single bullet fallback.");
        }

        #[cfg(unix)]
        #[test]
        fn test_full_single_choice_direct_vs_multi_candidate_model_and_all_kept_precedence() {
            let _guard = pin_stage_now("2026-03-15T18:00:00Z");
            // 1. Mixed 1-candidate (Sun) + 2-candidate (Mon) must call Generate.
            let (root, paths, context) = test_fixture("20260308", &["Sunday solo."], true);
            fs::create_dir_all(context.journal.join("chronicle/20260309/mic/090000_60")).unwrap();
            fs::create_dir_all(context.journal.join("chronicle/20260309/talents")).unwrap();
            fs::write(
                context
                    .journal
                    .join("chronicle/20260309/talents/morning_briefing.json"),
                json!({
                    "metadata": {"generated": "2026-03-10T07:00:00", "model": "test"},
                    "yesterday": ["Monday first.", "Monday second longer option."]
                })
                .to_string(),
            )
            .unwrap();

            let resp = generated_response_value(
                r#"{"selections":{"S00":"M000","S01":"M001"}}"#,
                Value::Null,
            );
            let stub = sequenced_one_shot_stub(root.path(), &[resp]);
            let generate = OneShotClient::at_path(&stub);
            let mut output = Vec::new();
            let outcome = execute_request(
                json!({"name": "weekly_reflection", "day": "20260308", "today": "20260316"})
                    .as_object()
                    .unwrap()
                    .clone(),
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
            assert_eq!(
                stub_invocation_count(&stub),
                1,
                "2-candidate slot requires model"
            );
            let doc: Value = serde_json::from_str(
                &fs::read_to_string(context.journal.join("reflections/weekly/20260308.json"))
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(doc["selection"]["status"], "model");

            // 2. Re-running the same week takes ALL_KEPT and preserves selection.status="model"
            //    (must NOT overwrite with "direct" even though kept slots narrow to 1 candidate).
            let stub2_dir = root.path().join("rerun");
            fs::create_dir_all(&stub2_dir).unwrap();
            let stub2 = sequenced_one_shot_stub(&stub2_dir, &[]);
            let generate2 = OneShotClient::at_path(&stub2);
            let mut output2 = Vec::new();
            let outcome2 = execute_request(
                json!({"name": "weekly_reflection", "day": "20260308", "today": "20260316"})
                    .as_object()
                    .unwrap()
                    .clone(),
                &paths,
                &context,
                &generate2,
                &mut output2,
                &solstone_core_generate::Cancellation::never(),
            );
            assert!(
                matches!(outcome2, RuntimeOutcome::Finished { .. }),
                "{outcome2:?}"
            );
            assert_eq!(stub_invocation_count(&stub2), 0, "ALL_KEPT skips model");
            let doc2: Value = serde_json::from_str(
                &fs::read_to_string(context.journal.join("reflections/weekly/20260308.json"))
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(doc2["selection"]["status"], "model");
            assert_eq!(doc2["selection"]["model"], "google/gemini");
        }
    }
}
