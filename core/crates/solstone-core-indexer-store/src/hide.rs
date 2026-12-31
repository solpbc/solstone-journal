// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a hide keeps out of search, decided as each file is indexed.
//!
//! A hide moves no file: what is hidden is written in a journal file this
//! module reads. A hidden activity's entry, a hidden person's notes, a name
//! hidden in a facet's detections, an output of a hidden activity, a week page
//! with anything left out, and every body file of a day the owner hid are kept
//! out of the index; every other entry of the same file keeps its position. When a hide can't be decided because
//! the file that says it can't be read, the file is indexed with nothing and
//! tried again on the next scan.
//!
//! What was made from a recording that went to the trash is decided here too:
//! an activity row naming a segment no longer in the journal, and that
//! activity's outputs, are out; a day's briefing and its week's page are out
//! while the journal is making them again for a delete; and a day's pulse,
//! which no one makes again, is out when that day or the day before holds a
//! recording that went to the trash.
//!
//! One [`HideCache`] serves one scan pass, one scan turn, one drain batch or
//! one rescan, so each facet's hides and each day's hidden activities are read
//! once for all the files that need them.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use serde_json::Value;
use solstone_core_entity::hidden_names::{HiddenKeys, facet_hidden_keys, link_folder_hidden};
use solstone_core_format::content::body_hidden_days::{
    HIDDEN_DAYS_RELATIVE_PATH, HiddenDays, is_day, read_hidden_days,
};
use solstone_core_format::content::body_records::{BODY_RECORD_STREAMS, BODY_RECORDS_FILE};
use solstone_core_format::content::strava_body::{STRAVA_STREAM, STRAVA_TILE_FILE};
use solstone_core_format::content::week_left_out::{
    LEFT_OUT_RELATIVE_PATH, LeftOut, WeekPageKeys, read_left_out, read_week_page_keys,
};
use solstone_core_format::content::{
    Family, IndexChunk, activity_reference, indexed, is_hidden_activity,
};
use solstone_core_journal_io::trash_asks::{TrashPending, trash_pending};

/// The day's body document, as search names it.
const BODY_DOCUMENT: &str = "body.md";
use solstone_core_format::paths::resolve_journal_path;

/// What of one file goes into the index.
#[derive(Debug, Clone)]
pub(crate) enum FileHide {
    /// Every chunk [`indexed`] keeps.
    Index,
    /// The detected rows whose names the facet doesn't hide.
    DetectedNames(Rc<HiddenKeys>),
    /// An activity day file's rows, but not those naming a segment that is
    /// no longer in the journal, nor, when `body_out` (the day of body data is
    /// hidden, or which days are can't be read), a body record's or a Strava
    /// workout's; `retry` says why the file is tried again, when it must be.
    ActivityRows {
        body_out: bool,
        retry: Option<solstone_core_cli_copy::MessageDetail>,
        gone: Arc<HashSet<String>>,
    },
    /// Nothing: the whole file is hidden.
    Skip,
    /// Nothing for now: what is hidden can't be read. Says which store.
    Undecidable(solstone_core_cli_copy::MessageDetail),
}

impl FileHide {
    /// Whether `chunk` of a `family` file goes into the index.
    pub(crate) fn keeps(&self, family: Family, chunk: &IndexChunk) -> bool {
        if !indexed(family, chunk) {
            return false;
        }
        match self {
            Self::Index => true,
            Self::DetectedNames(keys) => !chunk
                .source
                .as_ref()
                .and_then(|source| {
                    let name = source.get("name").and_then(Value::as_str)?;
                    let entity_type = source.get("type").and_then(Value::as_str);
                    Some((name, entity_type))
                })
                .is_some_and(|(name, entity_type)| keys.is_hidden_typed(name, entity_type)),
            Self::ActivityRows { body_out, gone, .. } => {
                !(*body_out && is_body_chunk(chunk))
                    && !chunk
                        .source
                        .as_ref()
                        .and_then(|source| source.get("id"))
                        .and_then(Value::as_str)
                        .is_some_and(|id| gone.contains(id))
            }
            Self::Skip | Self::Undecidable(_) => false,
        }
    }

    /// Why the file must be indexed again on the next scan, when it must.
    pub(crate) fn retry(&self) -> Option<&solstone_core_cli_copy::MessageDetail> {
        match self {
            Self::ActivityRows { retry, .. } => retry.as_ref(),
            _ => None,
        }
    }
}

/// The rows of one activity day file, as far as hides go.
#[derive(Debug, Default)]
struct DayRows {
    hidden: HashSet<String>,
    visible: HashSet<String>,
    /// A line that isn't a record: it could be any id's row.
    damaged: bool,
    /// The file couldn't be read at all.
    unreadable: Option<solstone_core_cli_copy::MessageDetail>,
    /// Rows naming a segment that is no longer in the journal.
    gone: Arc<HashSet<String>>,
}

impl DayRows {
    /// Whether `id` is hidden, or may be: a damaged line could be its row.
    /// `None` when the day holds no such activity.
    fn hides(&self, id: &str) -> Option<bool> {
        if self.hidden.contains(id) {
            Some(true)
        } else if self.visible.contains(id) {
            Some(false)
        } else {
            (self.damaged || self.unreadable.is_some()).then_some(true)
        }
    }
}

/// The index can still hold a row after its hide was saved. Check those
/// rows against the same stores and renderer as the writer. One reader
/// serves one request. Keep just the last rendered file, never a journal
/// of rendered text.
#[derive(Default)]
pub struct SearchVisibility {
    facets: HashMap<String, Option<HiddenKeys>>,
    folders: HashMap<String, bool>,
    last: Option<(String, Vec<IndexChunk>)>,
    days: HashMap<(String, String), DayRows>,
    week_hides: WeekHides,
    /// Week pages: whether one can be shown whole.
    weeks: HashMap<String, bool>,
}

impl SearchVisibility {
    /// Only called on the candidate rows of the affected families.
    pub fn admits(&mut self, journal: &Path, rel: &str, idx: i64, text: &str) -> bool {
        let component = |s: &str| {
            !s.contains(['\\', ':']) && Path::new(s).file_name().and_then(|v| v.to_str()) == Some(s)
        };
        if let Some(id) = rel.strip_prefix("entity_search:") {
            return component(id)
                && *self.folders.entry(rel.to_owned()).or_insert_with(|| {
                    solstone_core_entity::read_entity_identity(journal, id)
                        .ok()
                        .flatten()
                        .is_some_and(|identity| {
                            !solstone_core_entity::entity_is_hidden(identity.value())
                        })
                });
        }
        if !rel.split('/').all(component) {
            return false;
        }
        let parts: Vec<_> = rel.split('/').collect();
        let (family, keys) = match parts.as_slice() {
            ["facets", facet, "entities", folder, _]
                if solstone_core_entity::facet_links::LinkDirs::for_facet(journal, facet)
                    .observations_rel(folder)
                    == rel =>
            {
                // An entry outlives its notes until the index hears they were
                // deleted, merged or moved.
                // Reading a single card should not open every other link in its facet.
                return *self.folders.entry(rel.to_owned()).or_insert_with(|| {
                    journal.join(rel).is_file()
                        && matches!(link_folder_hidden(journal, facet, folder), Ok(false))
                });
            }
            ["facets", facet, "entities", file] if is_detected_day(file) => {
                let Some(keys) = self
                    .facets
                    .entry((*facet).to_owned())
                    .or_insert_with(|| facet_hidden_keys(journal, facet).ok())
                    .as_ref()
                else {
                    return false;
                };
                if keys.entities().is_empty() && keys.owner_names().is_empty() {
                    return true;
                }
                (Family::FacetEntity, Some(keys))
            }
            ["facets", _, "experiences", file] if file.ends_with(".jsonl") => {
                (Family::Experience, None)
            }
            ["reflections", "weekly", file] if file.ends_with(".md") => {
                return self.admits_week_row(journal, rel, text);
            }
            _ => return true,
        };
        let Some(chunk) = usize::try_from(idx)
            .ok()
            .and_then(|idx| current(&mut self.last, journal, rel, family).get(idx))
        else {
            return false;
        };
        // A rewritten file may put an unrelated visible row at the old position.
        indexed(family, chunk)
            && chunk.content.trim() == text
            && keys.is_none_or(|keys| {
                chunk
                    .source
                    .as_ref()
                    .and_then(|row| {
                        let name = row.get("name").and_then(Value::as_str)?;
                        let entity_type = row.get("type").and_then(Value::as_str);
                        Some((name, entity_type))
                    })
                    .is_some_and(|(name, entity_type)| !keys.is_hidden_typed(name, entity_type))
            })
    }

    /// Each quote on a week page is followed by a link to the activity it was
    /// said in, and a hidden activity's words are out. A row can end before the
    /// link, when a day's quotes are too long for one, so such a row is out while
    /// anything the page quotes is hidden, or once the page no longer has it.
    /// A row of an older page stands on its own.
    fn admits_week_row(&mut self, journal: &Path, rel: &str, text: &str) -> bool {
        // A queued index refresh can lag behind both deletion and repair.
        if !self.week_hides.visible(journal, rel)
            || !current(&mut self.last, journal, rel, Family::Markdown)
                .iter()
                .any(|row| row.content.trim() == text)
        {
            return false;
        }
        if is_week_memory(text) {
            return true;
        }
        if self.quotes_hidden(journal, text) {
            return false;
        }
        if is_week_quote(text) {
            return true;
        }
        is_older_week_row(text) || self.admits_whole_week(journal, rel)
    }

    /// Whether the week page at `rel` can be read, and quotes nothing hidden.
    pub fn admits_whole_week(&mut self, journal: &Path, rel: &str) -> bool {
        if let Some(whole) = self.weeks.get(rel) {
            return *whole;
        }
        if !self.week_hides.visible(journal, rel) {
            return false;
        }
        let quotes: Vec<String> = current(&mut self.last, journal, rel, Family::Markdown)
            .iter()
            .map(|row| row.content.trim().to_owned())
            .collect();
        let whole = !quotes.is_empty()
            && !quotes
                .iter()
                .any(|text| !is_week_memory(text) && self.quotes_hidden(journal, text));
        self.weeks.insert(rel.to_owned(), whole);
        whole
    }

    fn quotes_hidden(&mut self, journal: &Path, text: &str) -> bool {
        text.split_whitespace()
            .filter_map(|word| {
                activity_reference(word.trim_matches(|c: char| "()[].,;:!?\"'".contains(c)))
            })
            .any(|(facet, day, id)| self.activity_hidden(journal, &facet, &day, &id))
    }

    /// An activity that moved to another facet is hidden there, and the link
    /// still names the old one. Two facets can each have an activity with the
    /// same id, so one that hides it decides, whatever the others say.
    fn activity_hidden(&mut self, journal: &Path, facet: &str, day: &str, id: &str) -> bool {
        if let Some(hidden) = self.day(journal, facet, day).hides(id) {
            return hidden;
        }
        let (mut visible, mut unsure) = (false, false);
        for entry in fs::read_dir(journal.join("facets"))
            .into_iter()
            .flatten()
            .flatten()
        {
            // A dot folder is what a stopped merge left behind, not a facet.
            let Ok(facet) = entry.file_name().into_string() else {
                continue;
            };
            if facet.starts_with('.') || !entry.path().is_dir() {
                continue;
            }
            let rows = self.day(journal, &facet, day);
            if rows.hidden.contains(id) {
                return true;
            }
            visible |= rows.visible.contains(id);
            unsure |= rows.hides(id) == Some(true);
        }
        unsure && !visible
    }

    fn day(&mut self, journal: &Path, facet: &str, day: &str) -> &DayRows {
        self.days
            .entry((facet.to_owned(), day.to_owned()))
            .or_insert_with(|| read_day_hides(journal, facet, day, |_, _| {}))
    }
}

/// The file's entries as they would be written now; none when it can't be read.
fn current<'a>(
    last: &'a mut Option<(String, Vec<IndexChunk>)>,
    journal: &Path,
    rel: &str,
    family: Family,
) -> &'a [IndexChunk] {
    if !last.as_ref().is_some_and(|(path, _)| path == rel) {
        *last = Some((
            rel.to_owned(),
            current_chunks(journal, rel, family).unwrap_or_default(),
        ));
    }
    last.as_ref().map_or(&[], |(_, rows)| rows)
}

/// A week page's memory ends in the briefing it came from.
fn is_week_memory(text: &str) -> bool {
    !is_older_week_row(text) && text.ends_with("/talents/morning_briefing")
}

/// Week pages were once prose with links inline, under headings, and an entry
/// starts with its heading and a blank line. The pages written since have no
/// headings, though a piece of a long quote can start with a `#` of its own.
fn is_older_week_row(text: &str) -> bool {
    text.starts_with('#') && text.contains("\n\n")
}

/// A week page's quotes end in the activity the last one was said in.
fn is_week_quote(text: &str) -> bool {
    text.split_whitespace()
        .next_back()
        .is_some_and(|last| activity_reference(last).is_some())
}

fn current_chunks(journal: &Path, rel: &str, family: Family) -> Option<Vec<IndexChunk>> {
    use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
    let root = JournalRoot::open(journal).ok()?;
    let file = read_relative_file_bounded(&root, Path::new(rel), 16 * 1024 * 1024).ok()??;
    let text = std::str::from_utf8(&file.bytes).ok()?;
    Some(solstone_core_format::content::produce_chunks(family, rel, text).chunks)
}

/// The hides read so far in one pass.
#[derive(Default)]
pub(crate) struct HideCache {
    facets: HashMap<String, Result<Rc<HiddenKeys>, String>>,
    folders: HashMap<(String, String), Result<bool, String>>,
    days: HashMap<(String, String), Rc<DayRows>>,
    week_hides: WeekHides,
    hidden_days: Option<HiddenDays>,
    tombstoned: HashMap<String, bool>,
}

impl HideCache {
    /// What of the file at `rel` goes into the index.
    pub(crate) fn decide(&mut self, journal: &Path, rel: &str) -> FileHide {
        let parts: Vec<&str> = rel.split('/').collect();
        match parts.as_slice() {
            ["facets", facet, "entities", file] if is_detected_day(file) => {
                match self.facet_keys(journal, facet) {
                    Ok(keys) => FileHide::DetectedNames(keys),
                    Err(error) => FileHide::Undecidable(error.into()),
                }
            }
            ["facets", facet, "entities", folder, "observations.jsonl"] => {
                match self.folder_hidden(journal, facet, folder) {
                    Ok(true) => FileHide::Skip,
                    Ok(false) => FileHide::Index,
                    Err(error) => FileHide::Undecidable(error.into()),
                }
            }
            ["facets", facet, "activities", file] => match file.strip_suffix(".jsonl") {
                Some(day) if is_day(day) => {
                    let (body_out, retry) = match self.body_day(journal, day) {
                        FileHide::Index => (false, None),
                        FileHide::Undecidable(cause) => (true, Some(cause)),
                        _ => (true, None),
                    };
                    let gone = Arc::clone(&self.day_rows(journal, facet, day).gone);
                    if !body_out && gone.is_empty() {
                        FileHide::Index
                    } else {
                        FileHide::ActivityRows {
                            body_out,
                            retry,
                            gone,
                        }
                    }
                }
                _ => FileHide::Index,
            },
            ["facets", facet, "activities", day, id, file] if file.ends_with(".md") => {
                let rows = self.day_rows(journal, facet, day);
                if rows.hidden.contains(*id) || rows.gone.contains(*id) {
                    FileHide::Skip
                } else if rows.visible.contains(*id) {
                    FileHide::Index
                } else if let Some(error) = &rows.unreadable {
                    FileHide::Undecidable(error.clone())
                } else if rows.damaged {
                    FileHide::Undecidable(solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.journal.indexer.hidden.damaged",
                        [("path", &(format!("facets/{facet}/activities/{day}.jsonl")))],
                    ))
                } else {
                    FileHide::Index
                }
            }
            // Chronicle files are named from the day, without `chronicle/`.
            [day, stream, _, file] if is_body_file(stream, file) => self.body_day(journal, day),
            // What thinking once wrote under a body window or a Strava workout's
            // piece goes with its day too.
            [day, stream, _, "talents", ..] if is_body_stream(stream) && is_day(day) => {
                self.body_day(journal, day)
            }
            [day, BODY_DOCUMENT] if is_day(day) => self.body_day(journal, day),
            [day, "talents", "morning_briefing.json"] if is_day(day) => {
                match self.week_hides.trash_asks(journal) {
                    Ok(pending) if pending.briefings.contains(*day) => FileHide::Skip,
                    Ok(_) => FileHide::Index,
                    Err(error) => FileHide::Undecidable(error),
                }
            }
            [day, "talents", "pulse.jsonl"] if is_day(day) => {
                let before = previous_day(day);
                if self.tombstoned(journal, day)
                    || before.is_some_and(|before| self.tombstoned(journal, &before))
                {
                    FileHide::Skip
                } else {
                    FileHide::Index
                }
            }
            ["reflections", "weekly", file] => match file.strip_suffix(".md") {
                Some(start) => self.week_hides.week_page(journal, start),
                None => FileHide::Index,
            },
            _ => FileHide::Index,
        }
    }

    fn facet_keys(&mut self, journal: &Path, facet: &str) -> Result<Rc<HiddenKeys>, String> {
        self.facets
            .entry(facet.to_owned())
            .or_insert_with(|| {
                facet_hidden_keys(journal, facet)
                    .map(Rc::new)
                    .map_err(|error| error.to_string())
            })
            .clone()
    }

    /// Whether a link folder's notes are hidden. The facet's own answer
    /// stands when it has one; when something elsewhere in the facet can't be
    /// read, the folder is decided alone.
    fn folder_hidden(&mut self, journal: &Path, facet: &str, folder: &str) -> Result<bool, String> {
        if let Ok(keys) = self.facet_keys(journal, facet) {
            return Ok(keys.hides_folder(folder));
        }
        self.folders
            .entry((facet.to_owned(), folder.to_owned()))
            .or_insert_with(|| {
                link_folder_hidden(journal, facet, folder).map_err(|error| error.to_string())
            })
            .clone()
    }

    fn day_rows(&mut self, journal: &Path, facet: &str, day: &str) -> Rc<DayRows> {
        Rc::clone(
            self.days
                .entry((facet.to_owned(), day.to_owned()))
                .or_insert_with(|| Rc::new(read_day_rows(journal, facet, day))),
        )
    }

    /// Whether something the owner hid is, or may be, in the activity file at
    /// `rel`: the activity itself, or any in a day's list of them.
    pub(crate) fn may_hide_activity(&mut self, journal: &Path, rel: &str) -> bool {
        let mut parts = rel.split('/').skip(1);
        let (Some(facet), Some(day)) = (parts.next(), parts.nth(1)) else {
            return false;
        };
        let rows = self.day_rows(journal, facet, day.strip_suffix(".jsonl").unwrap_or(day));
        if rows.damaged || rows.unreadable.is_some() {
            return true;
        }
        match (day.strip_suffix(".jsonl"), parts.next()) {
            (None, Some(id)) => rows.hidden.contains(id),
            (day, _) => {
                !rows.hidden.is_empty()
                    || day
                        .is_some_and(|day| !matches!(self.body_day(journal, day), FileHide::Index))
            }
        }
    }

    /// A body file of `day`: nothing of it while the owner hides the day.
    fn body_day(&mut self, journal: &Path, day: &str) -> FileHide {
        let hidden = self
            .hidden_days
            .get_or_insert_with(|| read_hidden_days(journal));
        match hidden.hides(day) {
            Some(false) => FileHide::Index,
            Some(true) => FileHide::Skip,
            None => FileHide::Undecidable(solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.hidden.days",
                [("path", &(HIDDEN_DAYS_RELATIVE_PATH))],
            )),
        }
    }

    /// Whether `day` holds a recording that went to the trash.
    fn tombstoned(&mut self, journal: &Path, day: &str) -> bool {
        *self
            .tombstoned
            .entry(day.to_owned())
            .or_insert_with(|| solstone_core_segment::day_has_tombstone(journal, day))
    }
}

#[derive(Default)]
struct WeekHides {
    left_out: Option<LeftOut>,
    trash_asks: Option<Result<TrashPending, solstone_core_cli_copy::MessageDetail>>,
}

impl WeekHides {
    fn visible(&mut self, journal: &Path, rel: &str) -> bool {
        rel.strip_prefix("reflections/weekly/")
            .and_then(|file| file.strip_suffix(".md"))
            .is_some_and(|start| matches!(self.week_page(journal, start), FileHide::Index))
    }

    /// The trash's pending asks, read once a pass.
    fn trash_asks(
        &mut self,
        journal: &Path,
    ) -> Result<&TrashPending, solstone_core_cli_copy::MessageDetail> {
        self.trash_asks
            .get_or_insert_with(|| {
                trash_pending(journal).map_err(|error| {
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.journal.indexer.hidden.trash",
                        [("error", &(error))],
                    )
                })
            })
            .as_ref()
            .map_err(Clone::clone)
    }

    fn week_page(&mut self, journal: &Path, start: &str) -> FileHide {
        if solstone_core_journal_io::week_publication_pending(journal, start) {
            return FileHide::Skip;
        }
        match self.trash_asks(journal) {
            Ok(pending) if pending.weeks.contains(start) => return FileHide::Skip,
            Ok(_) => {}
            Err(error) => return FileHide::Undecidable(error),
        }
        let left_out = self.left_out.get_or_insert_with(|| read_left_out(journal));
        let keys = match left_out {
            LeftOut::None => return FileHide::Index,
            LeftOut::Keys(keys) if keys.is_empty() => return FileHide::Index,
            LeftOut::Keys(keys) => keys,
            // A later version's store may leave out more than this one reads:
            // no week page is indexed until it reads whole.
            LeftOut::Partly(..) | LeftOut::Unreadable => {
                return FileHide::Undecidable(solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.hidden.weeks",
                    [("path", &(LEFT_OUT_RELATIVE_PATH))],
                ));
            }
        };
        match read_week_page_keys(journal, start) {
            WeekPageKeys::Keys(page) if page.is_disjoint(keys) => FileHide::Index,
            WeekPageKeys::Keys(_) => FileHide::Skip,
            WeekPageKeys::Absent | WeekPageKeys::Unreadable => {
                FileHide::Undecidable(solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.hidden.week",
                    [("path", &(format!("reflections/weekly/{start}.json")))],
                ))
            }
        }
    }
}

/// A body record's or a Strava workout's entry.
fn is_body_chunk(chunk: &IndexChunk) -> bool {
    chunk.source.as_ref().is_some_and(|source| {
        source.get("source").and_then(Value::as_str) == Some("body")
            || source.get("stream").and_then(Value::as_str) == Some(STRAVA_STREAM)
    })
}

/// The day before `day` (`YYYYMMDD`).
fn previous_day(day: &str) -> Option<String> {
    let date = solstone_core_time::parse_day(day)?;
    Some(solstone_core_time::day_key(date.yesterday().ok()?))
}

/// A stream that holds body windows or Strava workouts.
fn is_body_stream(stream: &str) -> bool {
    BODY_RECORD_STREAMS.contains(&stream) || stream == STRAVA_STREAM
}

/// A body window's records or a Strava workout's piece.
fn is_body_file(stream: &str, file: &str) -> bool {
    (BODY_RECORD_STREAMS.contains(&stream) && file == BODY_RECORDS_FILE)
        || (stream == STRAVA_STREAM && file == STRAVA_TILE_FILE)
}

/// A facet's detected names for a day, named as the index names them: any
/// all-digit file name, not only a valid `YYYYMMDD`.
fn is_detected_day(file: &str) -> bool {
    file.strip_suffix(".jsonl")
        .is_some_and(|stem| !stem.is_empty() && stem.bytes().all(|byte| byte.is_ascii_digit()))
}

fn read_day_rows(journal: &Path, facet: &str, day: &str) -> DayRows {
    let mut gone = HashSet::new();
    let mut gone_segments = solstone_core_segment::GoneSegments::new(journal, day);
    let mut rows = read_day_hides(journal, facet, day, |id, record| {
        // Only a recording that went to the trash takes its activity out of
        // search; one whose day is just not on disk keeps its rows.
        if gone_segments.record_names_removed_segment(record) {
            gone.insert(id.to_owned());
        }
    });
    rows.gone = Arc::new(gone);
    rows
}

/// Which of a day's activities are hidden. `each` sees every record with an id.
fn read_day_hides(
    journal: &Path,
    facet: &str,
    day: &str,
    mut each: impl FnMut(&str, &serde_json::Map<String, Value>),
) -> DayRows {
    let rel = format!("facets/{facet}/activities/{day}.jsonl");
    let text = match resolve_journal_path(journal, &rel).map(fs::read_to_string) {
        Ok(Ok(text)) => text,
        Ok(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            return DayRows::default();
        }
        Ok(Err(error)) => {
            return DayRows {
                unreadable: Some(solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.hidden.activity",
                    [("rel", &(rel)), ("error", &(error))],
                )),
                ..DayRows::default()
            };
        }
        Err(error) => {
            return DayRows {
                unreadable: Some(solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.journal.indexer.hidden.activity",
                    [("rel", &(rel)), ("error", &(error))],
                )),
                ..DayRows::default()
            };
        }
    };
    let mut rows = DayRows::default();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let Ok(Value::Object(record)) = serde_json::from_str::<Value>(line) else {
            rows.damaged = true;
            continue;
        };
        let Some(id) = record.get("id").and_then(Value::as_str) else {
            continue;
        };
        each(id, &record);
        if is_hidden_activity(&record) {
            rows.hidden.insert(id.to_owned());
        } else {
            rows.visible.insert(id.to_owned());
        }
    }
    rows
}
