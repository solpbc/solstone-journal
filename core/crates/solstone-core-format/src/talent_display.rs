// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Display provenance for text supplied by a Pulse or Story writer.

use std::borrow::Cow;
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use solstone_core_window_catalog::{strings, text};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Copy<T = String> {
    PulseTitle,
    PulseBody,
    RecentEntities { error: T },
    MissingDay,
    MissingSegmentId,
    MissingSegment { segment: T },
    MissingSegmentSummary { segment: T },
    InvalidSense { segment: T },
    UnreadableSense { segment: T, error: T },
    SenseLimit { segment: T },
    MissingActivityId { activity: T },
    MissingActivity,
    UnreadableActivities { facet: T, error: T },
    ActivityNotFound { facet: T, activity: T },
    CurrentAwareness { error: T },
    ImportAwareness { error: T },
    OwnerMessage { date: T, quote: T },
    AgentMessage { date: T, quote: T },
    OwnerSpeech { quote: T },
    NamedSpeech { name: T, quote: T },
    // How each quotation from someone the journal can't place was written before
    // a run of them was introduced once. Saved receipts still hold it.
    UnknownSpeech { quote: T },
    SomeoneSaid { quotes: Vec<T> },
    NumberedSpeech { speaker: T, quote: T },
    ScreenNotes,
    Recorded { date: T },
    RecordedApp { date: T, app: T },
    NoDate,
    NoDateSender { sender: T },
}

impl<T> Copy<T> {
    pub(crate) fn is_story(&self) -> bool {
        matches!(
            self,
            Self::OwnerMessage { .. }
                | Self::AgentMessage { .. }
                | Self::OwnerSpeech { .. }
                | Self::NamedSpeech { .. }
                | Self::UnknownSpeech { .. }
                | Self::SomeoneSaid { .. }
                | Self::NumberedSpeech { .. }
                | Self::ScreenNotes
                | Self::Recorded { .. }
                | Self::RecordedApp { .. }
                | Self::NoDate
                | Self::NoDateSender { .. }
        )
    }
    pub(crate) fn is_gap(&self) -> bool {
        !self.is_story() && !matches!(self, Self::PulseTitle | Self::PulseBody)
    }
    pub(crate) fn map_text<U>(&self, mut f: impl FnMut(&T) -> Option<U>) -> Option<Copy<U>> {
        Some(match self {
            Self::PulseTitle => Copy::PulseTitle,
            Self::PulseBody => Copy::PulseBody,
            Self::RecentEntities { error } => Copy::RecentEntities { error: f(error)? },
            Self::MissingDay => Copy::MissingDay,
            Self::MissingSegmentId => Copy::MissingSegmentId,
            Self::MissingSegment { segment } => Copy::MissingSegment {
                segment: f(segment)?,
            },
            Self::MissingSegmentSummary { segment } => Copy::MissingSegmentSummary {
                segment: f(segment)?,
            },
            Self::InvalidSense { segment } => Copy::InvalidSense {
                segment: f(segment)?,
            },
            Self::UnreadableSense { segment, error } => Copy::UnreadableSense {
                segment: f(segment)?,
                error: f(error)?,
            },
            Self::SenseLimit { segment } => Copy::SenseLimit {
                segment: f(segment)?,
            },
            Self::MissingActivityId { activity } => Copy::MissingActivityId {
                activity: f(activity)?,
            },
            Self::MissingActivity => Copy::MissingActivity,
            Self::UnreadableActivities { facet, error } => Copy::UnreadableActivities {
                facet: f(facet)?,
                error: f(error)?,
            },
            Self::ActivityNotFound { facet, activity } => Copy::ActivityNotFound {
                facet: f(facet)?,
                activity: f(activity)?,
            },
            Self::CurrentAwareness { error } => Copy::CurrentAwareness { error: f(error)? },
            Self::ImportAwareness { error } => Copy::ImportAwareness { error: f(error)? },
            Self::OwnerMessage { date, quote } => Copy::OwnerMessage {
                date: f(date)?,
                quote: f(quote)?,
            },
            Self::AgentMessage { date, quote } => Copy::AgentMessage {
                date: f(date)?,
                quote: f(quote)?,
            },
            Self::OwnerSpeech { quote } => Copy::OwnerSpeech { quote: f(quote)? },
            Self::NamedSpeech { name, quote } => Copy::NamedSpeech {
                name: f(name)?,
                quote: f(quote)?,
            },
            Self::UnknownSpeech { quote } => Copy::UnknownSpeech { quote: f(quote)? },
            Self::SomeoneSaid { quotes } => Copy::SomeoneSaid {
                quotes: quotes.iter().map(f).collect::<Option<Vec<_>>>()?,
            },
            Self::NumberedSpeech { speaker, quote } => Copy::NumberedSpeech {
                speaker: f(speaker)?,
                quote: f(quote)?,
            },
            Self::ScreenNotes => Copy::ScreenNotes,
            Self::Recorded { date } => Copy::Recorded { date: f(date)? },
            Self::RecordedApp { date, app } => Copy::RecordedApp {
                date: f(date)?,
                app: f(app)?,
            },
            Self::NoDate => Copy::NoDate,
            Self::NoDateSender { sender } => Copy::NoDateSender { sender: f(sender)? },
        })
    }
}

impl Copy {
    pub(crate) fn line(&self, locale: &str, compact_owner: bool) -> String {
        match self {
            Self::OwnerSpeech { quote } if compact_owner => strings(
                locale,
                "journal.window.talent.story.line.owner",
                [("quote", quote)],
            ),
            Self::OwnerMessage { date, quote } if compact_owner => strings(
                locale,
                "journal.window.talent.story.line.message.owner",
                [("date", date), ("quote", quote)],
            ),
            _ => self.render(locale),
        }
    }
    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::PulseTitle => text(locale, "journal.window.talent.pulse.title.unavailable"),
            Self::PulseBody => text(locale, "journal.window.talent.pulse.body.unavailable"),
            Self::RecentEntities { error } => strings(
                locale,
                "journal.window.talent.pulse.gap.recent",
                [("error", error)],
            ),
            Self::MissingDay => text(locale, "journal.window.talent.pulse.gap.day"),
            Self::MissingSegmentId => text(locale, "journal.window.talent.pulse.gap.segment.id"),
            Self::MissingSegment { segment } => strings(
                locale,
                "journal.window.talent.pulse.gap.segment.missing",
                [("segment", segment)],
            ),
            Self::MissingSegmentSummary { segment } => strings(
                locale,
                "journal.window.talent.pulse.gap.segment.summary",
                [("segment", segment)],
            ),
            Self::InvalidSense { segment } => strings(
                locale,
                "journal.window.talent.pulse.gap.sense.invalid",
                [("segment", segment)],
            ),
            Self::UnreadableSense { segment, error } => strings(
                locale,
                "journal.window.talent.pulse.gap.sense.read",
                [("segment", segment), ("error", error)],
            ),
            Self::SenseLimit { segment } => strings(
                locale,
                "journal.window.talent.pulse.gap.sense.limit",
                [("segment", segment)],
            ),
            Self::MissingActivityId { activity } => strings(
                locale,
                "journal.window.talent.pulse.gap.activity.id",
                [("activity", activity)],
            ),
            Self::MissingActivity => text(locale, "journal.window.talent.pulse.gap.activity.empty"),
            Self::UnreadableActivities { facet, error } => strings(
                locale,
                "journal.window.talent.pulse.gap.activities.read",
                [("facet", facet), ("error", error)],
            ),
            Self::ActivityNotFound { facet, activity } => strings(
                locale,
                "journal.window.talent.pulse.gap.activity.missing",
                [("facet", facet), ("activity", activity)],
            ),
            Self::CurrentAwareness { error } => strings(
                locale,
                "journal.window.talent.pulse.gap.awareness.current",
                [("error", error)],
            ),
            Self::ImportAwareness { error } => strings(
                locale,
                "journal.window.talent.pulse.gap.awareness.import",
                [("error", error)],
            ),
            Self::OwnerMessage { date, quote } => strings(
                locale,
                "journal.window.talent.story.message.owner",
                [("date", date), ("quote", quote)],
            ),
            Self::AgentMessage { date, quote } => strings(
                locale,
                "journal.window.talent.story.message.agent",
                [("date", date), ("quote", quote)],
            ),
            Self::OwnerSpeech { quote } => strings(
                locale,
                "journal.window.talent.story.speech.owner",
                [("quote", quote)],
            ),
            Self::NamedSpeech { name, quote } => strings(
                locale,
                "journal.window.talent.story.speech.named",
                [("name", name), ("quote", quote)],
            ),
            Self::UnknownSpeech { quote } => strings(
                locale,
                "journal.window.talent.story.speech.unknown",
                [("quote", quote)],
            ),
            Self::SomeoneSaid { quotes } => {
                let mut quotes = quotes.iter();
                let first = quotes.next().map_or("", String::as_str);
                quotes.fold(
                    strings(
                        locale,
                        "journal.window.talent.story.speech.someone",
                        [("quote", first)],
                    ),
                    |said, quote| {
                        // What is said so far is the journal's own sentence, not
                        // a value to keep apart from it.
                        strings(
                            locale,
                            "journal.window.talent.story.speech.someone.more",
                            [("said", &said), ("quote", quote)],
                        )
                        .replacen(
                            &format!("\u{2068}{said}\u{2069}"),
                            &said,
                            1,
                        )
                    },
                )
            }
            Self::NumberedSpeech { speaker, quote } => strings(
                locale,
                "journal.window.talent.story.speech.numbered",
                [("speaker", speaker), ("quote", quote)],
            ),
            Self::ScreenNotes => text(locale, "journal.window.talent.story.notes.heading"),
            Self::Recorded { date } => strings(
                locale,
                "journal.window.talent.story.notes.recorded",
                [("date", date)],
            ),
            Self::RecordedApp { date, app } => strings(
                locale,
                "journal.window.talent.story.notes.recorded.app",
                [("date", date), ("app", app)],
            ),
            Self::NoDate => text(locale, "journal.window.talent.story.notes.date.missing"),
            Self::NoDateSender { sender } => strings(
                locale,
                "journal.window.talent.story.notes.date.missing.sender",
                [("sender", sender)],
            ),
        }
    }
}

impl Copy {
    /// This sentence in the English it was saved in before it was reworded.
    pub(crate) fn earlier(&self) -> Option<String> {
        match self {
            Self::NumberedSpeech { speaker, quote } => Some(format!(
                "Speaker {speaker}{NUMBERED_ASIDE} said: \"{quote}\""
            )),
            _ => None,
        }
    }
}

/// What a numbered speaker's sentence used to say after the number.
const NUMBERED_ASIDE: &str = ", whom the journal has not identified,";

/// `text` with every numbered speaker introduced as they are now. Saved
/// activities hold the longer sentence, in English.
#[must_use]
pub fn numbered_speech_shown(text: &str) -> Cow<'_, str> {
    if !text.contains(NUMBERED_ASIDE) {
        return Cow::Borrowed(text);
    }
    static WRITTEN: OnceLock<Regex> = OnceLock::new();
    WRITTEN
        .get_or_init(|| {
            Regex::new(&format!(r"\b(Speaker \d+){NUMBERED_ASIDE} said:"))
                .expect("the sentence is a pattern")
        })
        .replace_all(text, "$1 said:")
}

const SPOKEN_FIELDS: [&str; 2] = ["title", "description"];

fn story_body(record: &Map<String, Value>) -> Option<&Value> {
    record.get("story")?.get("body")
}

/// Whether an activity can hold a sentence [`project_numbered_speech`] rewrites.
#[must_use]
pub fn may_hold_numbered_speech(record: &Map<String, Value>) -> bool {
    SPOKEN_FIELDS
        .iter()
        .filter_map(|field| record.get(*field))
        .chain(story_body(record))
        .filter_map(Value::as_str)
        .any(|text| text.contains(NUMBERED_ASIDE))
}

/// Show an activity's numbered speakers as [`numbered_speech_shown`] does, and
/// leave anything the owner wrote or changed.
pub fn project_numbered_speech(record: &mut Map<String, Value>) {
    use crate::content::activity_field_held;
    if !may_hold_numbered_speech(record) {
        return;
    }
    let shorten = |value: &mut Value| {
        if let Value::String(text) = value
            && let Cow::Owned(shown) = numbered_speech_shown(text)
        {
            *text = shown;
        }
    };
    for field in SPOKEN_FIELDS {
        if !activity_field_held(record, field)
            && let Some(value) = record.get_mut(field)
        {
            shorten(value);
        }
    }
    if !activity_field_held(record, "story")
        && let Some(value) = record
            .get_mut("story")
            .and_then(|story| story.get_mut("body"))
    {
        shorten(value);
    }
}

/// How a stored sentence opens when the journal can't place who spoke: as it is
/// written now, and as older activities have it. Stored text is in English.
pub fn someone_said_openings() -> &'static [String; 2] {
    static OPENINGS: OnceLock<[String; 2]> = OnceLock::new();
    OPENINGS.get_or_init(|| {
        let quote = String::new();
        [
            Copy::SomeoneSaid {
                quotes: vec![quote.clone()],
            },
            Copy::UnknownSpeech { quote },
        ]
        .map(|copy| {
            let sentence = copy.render(solstone_core_window_catalog::ENGLISH);
            sentence.trim_end_matches(['"', ' ']).to_owned()
        })
    })
}

use crate::localized_chunks::LocalizedChunks;
use crate::stored_markdown::{Document, MAX_RECEIPT};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
use std::path::{Path, PathBuf};

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn display_path(source: &Path) -> PathBuf {
    source.with_extension("jsonl.display")
}

pub fn read(root: &Path, source: &Path) -> Option<Value> {
    let journal = JournalRoot::open(root).ok()?;
    let path = display_path(source);
    let observation =
        read_relative_file_bounded(&journal, path.strip_prefix(root).ok()?, MAX_RECEIPT).ok()??;
    serde_json::from_slice(&observation.bytes).ok()
}

/// Change one row under the caller's source lock, shared by every writer of these receipts.
/// Retire the previous receipt before replacing canonical bytes. A later failure
/// to save new metadata leaves the canonical record readable in English.
/// A file that no longer reads, or is too large to, is set aside when there is a
/// receipt to save.
pub fn publish(
    root: &Path,
    source: &Path,
    key: &str,
    receipt: Option<Value>,
) -> std::io::Result<()> {
    use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
    let path = display_path(source);
    let mut damaged = false;
    let mut rows: Map<String, Value> = match std::fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_file() && metadata.len() <= MAX_RECEIPT as u64 => {
            let journal = JournalRoot::open(root).map_err(std::io::Error::other)?;
            let relative = path.strip_prefix(root).map_err(std::io::Error::other)?;
            read_relative_file_bounded(&journal, relative, MAX_RECEIPT)
                .map_err(std::io::Error::other)?
                .and_then(|file| {
                    let rows = serde_json::from_slice(&file.bytes).ok();
                    damaged = rows.is_none();
                    rows
                })
                .unwrap_or_default()
        }
        Ok(_) if receipt.is_none() => return Ok(()), // Readers already reject this file.
        Ok(metadata) if metadata.is_file() => {
            // Too large to read.
            damaged = true;
            Map::new()
        }
        Ok(_) => {
            return Err(std::io::Error::other(
                "invalid talent display metadata file",
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Map::new(),
        Err(error) => return Err(error),
    };
    if let Some(receipt) = receipt {
        rows.insert(key.to_owned(), receipt);
    } else if rows.remove(key).is_none() {
        return Ok(());
    }
    let bytes = serde_json::to_vec(&rows)?;
    if bytes.len() > MAX_RECEIPT {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "talent display metadata is too large",
        ));
    }
    if damaged {
        solstone_core_journal_io::durability::set_aside(&path)?;
    }
    atomic_replace(path, &bytes, AtomicWriteOptions { mode: Some(0o600) })
        .map_err(std::io::Error::other)
}

pub fn pulse_receipt(record: &Map<String, Value>, fields: &Value) -> Value {
    json!({"version":1, "digest":hash(&serde_json::to_vec(record).expect("JSON record")), "fields":fields})
}

pub fn project_pulse(record: &mut Map<String, Value>, receipt: &Value, locale: &str) {
    if locale == "en-US"
        || receipt["version"] != 1
        || receipt["digest"] != hash(&serde_json::to_vec(record).expect("JSON record"))
    {
        return;
    }
    let fields = &receipt["fields"];
    if fields["fallback"] == true {
        for (field, copy) in [
            ("title", Copy::PulseTitle),
            ("one_sentence", Copy::PulseBody),
            ("full_details", Copy::PulseBody),
        ] {
            if let Some(Value::String(value)) = record.get_mut(field)
                && *value == copy.render("en-US")
            {
                *value = copy.render(locale)
            }
        }
    }
    if let Some(gaps) = record
        .get_mut("window")
        .and_then(|w| w.get_mut("gaps"))
        .and_then(Value::as_array_mut)
        && let Some(receipts) = fields["gaps"].as_array()
        && gaps.len() == receipts.len()
    {
        for (gap, receipt) in gaps.iter_mut().zip(receipts) {
            if let Some(shown) = gap
                .as_str()
                .and_then(|text| Document::project_talent(text, receipt, locale, Copy::is_gap))
            {
                *gap = shown.into()
            }
        }
    }
}

pub fn activity_path(root: &Path, facet: &str, day: &str) -> PathBuf {
    root.join("facets")
        .join(facet)
        .join("activities")
        .join(format!("{day}.jsonl"))
}

fn field_digest(record: &Map<String, Value>, field: &str) -> String {
    let edit = record
        .get("edits")
        .and_then(Value::as_array)
        .and_then(|edits| {
            edits.iter().enumerate().rev().find(|(_, edit)| {
                edit.get(crate::content::EDIT_REMOVED).is_none()
                    && edit
                        .get("fields")
                        .and_then(Value::as_array)
                        .is_some_and(|fields| fields.iter().any(|name| name == field))
            })
        });
    hash(&serde_json::to_vec(&(record.get("id"), record.get(field), edit)).expect("JSON activity"))
}

pub fn story_receipt(
    record: &Map<String, Value>,
    body: &Value,
    line_end: Option<usize>,
) -> Option<Value> {
    use crate::content::{activity_field_held, edit_names, edit_removed};
    let edit = record.get("edits")?.as_array()?.last()?.as_object()?;
    let written = |key| edit_names(edit, key) && !activity_field_held(record, key);
    if edit.get("actor")? != "story" || edit_removed(edit) || !written("story") {
        return None;
    }
    let mut lines = Map::new();
    for key in ["title", "description"] {
        if written(key) {
            lines.insert(key.into(), field_digest(record, key).into());
        }
    }
    Some(
        json!({"version":1,"digest":field_digest(record,"story"),"body":body,"lines":lines,"line_end":line_end}),
    )
}

pub fn project_story(record: &mut Map<String, Value>, receipts: &Value, locale: &str) {
    if locale == "en-US" {
        return;
    }
    let Some(receipt) = record
        .get("id")
        .and_then(Value::as_str)
        .and_then(|id| receipts.get(id))
    else {
        return;
    };
    if receipt["version"] != 1 || receipt["digest"] != field_digest(record, "story") {
        return;
    }
    let Some(body) = record.get_mut("story").and_then(|s| s.get_mut("body")) else {
        return;
    };
    let Some(shown) = body
        .as_str()
        .and_then(|s| Document::project_talent(s, &receipt["body"], locale, Copy::is_story))
    else {
        return;
    };
    // The opening line is derived only when the writer marked that exact field.
    // Screen notes come after the model body; a title from that body stays verbatim.
    let Some(source) = body.as_str() else { return };
    let english = source.to_owned();
    *body = shown.into();
    for key in ["title", "description"] {
        if receipt["lines"][key] == field_digest(record, key)
            && let Some(Value::String(value)) = record.get_mut(key)
            && let Some(end) = receipt["line_end"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
            && let Some(line) =
                Document::project_talent_prefix(&english, end, &receipt["body"], locale, value)
        {
            *value = line;
        }
    }
}

fn family(rel: &str) -> Option<crate::content::Family> {
    use crate::content::{Family, resolve_spec};
    let relative = rel.strip_prefix("chronicle/").unwrap_or(rel);
    let family = resolve_spec(relative)?.family;
    match family {
        Family::DayAccumulator if relative.ends_with("/talents/pulse.jsonl") => Some(family),
        Family::Activity | Family::MorningBriefing => Some(family),
        _ => None,
    }
}

pub fn indexed_path(rel: &str) -> bool {
    family(rel).is_some()
}

fn combined_stamp(bytes: &[u8], receipts: &Value) -> String {
    let mut digest = Sha256::new();
    digest.update(Sha256::digest(bytes));
    digest.update(serde_json::to_vec(receipts).expect("JSON receipt"));
    format!("{:x}", digest.finalize())
}

pub fn index_stamp(root: &Path, source: &Path, rel: &str, bytes: &[u8]) -> Option<String> {
    let family = family(rel)?;
    if family == crate::content::Family::MorningBriefing {
        return Some(hash(bytes));
    }
    match read(root, source) {
        Some(receipts) => Some(combined_stamp(bytes, &receipts)),
        None if family == crate::content::Family::Activity => Some(hash(bytes)),
        None => None,
    }
}

/// Load `rel` and its receipts when both still match `stamp`, and render its chunks in `locale`.
pub fn load(root: &Path, rel: &str, stamp: &str, locale: &str) -> Option<LocalizedChunks> {
    use crate::content::{
        Family, parse_jsonl_objects, produce_chunks, produce_chunks_by_shape,
        produce_chunks_by_shape_for_locale, produce_chunks_for_locale,
    };
    if locale == solstone_core_window_catalog::ENGLISH {
        return None;
    }
    let family = family(rel)?;
    let path = crate::paths::resolve_journal_path(root, rel).ok()?;
    let journal = JournalRoot::open(root).ok()?;
    let relative = path.strip_prefix(root).ok()?;
    let bytes = read_relative_file_bounded(&journal, relative, 32 * 1024 * 1024)
        .ok()??
        .bytes;
    if family == Family::MorningBriefing {
        if hash(&bytes) != stamp {
            return None;
        }
        let text = std::str::from_utf8(&bytes).ok()?;
        return LocalizedChunks::pair(
            produce_chunks(family, rel, text).chunks,
            produce_chunks_for_locale(family, rel, text, locale).chunks,
        );
    }
    let receipts = match read(root, &path) {
        Some(receipts) if combined_stamp(&bytes, &receipts) == stamp => Some(receipts),
        _ if family == Family::Activity && hash(&bytes) == stamp => None,
        _ => return None,
    };
    let mut rows = parse_jsonl_objects(std::str::from_utf8(&bytes).ok()?);
    let original = produce_chunks_by_shape(family, Some(rel), &rows).chunks;
    if let Some(receipts) = receipts {
        for (idx, row) in rows.iter_mut().enumerate() {
            if family == Family::Activity {
                project_story(row, &receipts, locale);
            } else if let Some(receipt) = receipts.get(idx.to_string()) {
                project_pulse(row, receipt, locale);
            }
        }
    }
    let shown = if family == Family::Activity {
        produce_chunks_by_shape_for_locale(family, Some(rel), &rows, locale).chunks
    } else {
        produce_chunks_by_shape(family, Some(rel), &rows).chunks
    };
    LocalizedChunks::pair(original, shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_from_someone_unknown_is_told_by_how_stored_sentences_open() {
        // The second is written in activities already saved. Rewording the
        // message it was made from would leave them unrecognised.
        assert_eq!(
            someone_said_openings(),
            &["Someone said:", "An unidentified speaker said:"]
        );
    }

    #[test]
    fn a_numbered_speaker_saved_with_the_longer_sentence_reads_as_one_saved_now() {
        let before = "Speaker 1, whom the journal has not identified, said: \"It shipped.\" Speaker 12, whom the journal has not identified, said: \"Speaker 2, whom we met.\"";
        let now = "Speaker 1 said: \"It shipped.\" Speaker 12 said: \"Speaker 2, whom we met.\"";
        assert_eq!(numbered_speech_shown(before), now);
        assert!(matches!(numbered_speech_shown(now), Cow::Borrowed(_)));
        let copy = |speaker: &str, quote: &str| Copy::NumberedSpeech {
            speaker: speaker.to_owned(),
            quote: quote.to_owned(),
        };
        // What the journal writes now is what it shows for the earlier one.
        let first = copy("1", "It shipped.");
        assert_eq!(
            numbered_speech_shown(&first.earlier().unwrap()),
            first.render("en-US")
        );

        let saved = |edits: Value| {
            json!({"id": "a", "title": before, "description": before,
                "story": {"body": before}, "edits": edits})
            .as_object()
            .unwrap()
            .clone()
        };
        let mut shown = saved(json!([]));
        project_numbered_speech(&mut shown);
        assert_eq!(shown["title"], now);
        assert_eq!(shown["description"], now);
        assert_eq!(shown["story"]["body"], now);
        // The owner's own title stays as they left it.
        let mut held = saved(json!([{"actor": "owner:update", "fields": ["title"]}]));
        project_numbered_speech(&mut held);
        assert_eq!(held["title"], before);
        assert_eq!(held["story"]["body"], now);
    }

    #[test]
    fn a_damaged_display_file_is_kept_beside_the_one_that_replaces_it() {
        for damaged in [&b"{\"a\":{\"version\":1},"[..], b"[]", b"\xff\xfe"] {
            let dir = tempfile::tempdir().unwrap();
            let source = activity_path(dir.path(), "work", "20260202");
            let folder = source.parent().unwrap();
            std::fs::create_dir_all(folder).unwrap();
            std::fs::write(&source, "{}\n").unwrap();
            let path = display_path(&source);
            std::fs::write(&path, damaged).unwrap();

            // With nothing to save there is nothing to replace it with.
            publish(dir.path(), &source, "a", None).unwrap();
            assert_eq!(std::fs::read(&path).unwrap(), damaged);
            assert_eq!(std::fs::read_dir(folder).unwrap().count(), 2);

            publish(dir.path(), &source, "b", Some(json!({"version": 1}))).unwrap();
            let kept = std::fs::read_dir(folder)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|file| *file != path && *file != source)
                .collect::<Vec<_>>();
            assert_eq!(kept.len(), 1, "{kept:?}");
            assert_eq!(std::fs::read(&kept[0]).unwrap(), damaged);
            publish(dir.path(), &source, "c", Some(json!({"version": 1}))).unwrap();
            assert_eq!(
                read(dir.path(), &source),
                Some(json!({"b": {"version": 1}, "c": {"version": 1}}))
            );
            assert_eq!(std::fs::read_dir(folder).unwrap().count(), 3);
        }
    }

    #[test]
    fn a_display_file_too_large_to_read_is_kept_beside_the_one_that_replaces_it() {
        let dir = tempfile::tempdir().unwrap();
        let source = activity_path(dir.path(), "work", "20260202");
        let folder = source.parent().unwrap();
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(&source, "{}\n").unwrap();
        let path = display_path(&source);
        let large = vec![b' '; MAX_RECEIPT + 1];
        std::fs::write(&path, &large).unwrap();

        publish(dir.path(), &source, "a", None).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), large);

        publish(dir.path(), &source, "b", Some(json!({"version": 1}))).unwrap();
        assert_eq!(
            read(dir.path(), &source),
            Some(json!({"b": {"version": 1}}))
        );
        let kept = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|file| *file != path && *file != source)
            .collect::<Vec<_>>();
        assert_eq!(kept.len(), 1, "{kept:?}");
        assert_eq!(std::fs::read(&kept[0]).unwrap(), large);

        // Whatever isn't a file is never moved or replaced.
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(publish(dir.path(), &source, "b", Some(json!({"version": 1}))).is_err());
        assert!(path.is_dir());
        #[cfg(unix)]
        {
            std::fs::remove_dir(&path).unwrap();
            std::os::unix::fs::symlink(&kept[0], &path).unwrap();
            assert!(publish(dir.path(), &source, "b", Some(json!({"version": 1}))).is_err());
            assert!(path.is_symlink());
            assert_eq!(std::fs::read(&kept[0]).unwrap(), large);
        }
    }

    /// Whether `rel` is loaded when `bytes` are stored at each of `places`.
    fn loads(places: &[&[&str]], bytes: &[u8], rel: &str) -> bool {
        let dir = tempfile::tempdir().unwrap();
        for place in places {
            let path = place
                .iter()
                .fold(dir.path().to_owned(), |path, part| path.join(part));
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        assert!(indexed_path(rel), "{rel}");
        load(dir.path(), rel, &hash(bytes), "fr").is_some()
    }

    #[test]
    fn a_path_in_the_trash_is_never_loaded() {
        let briefing = br#"{"yesterday":["A quiet day."]}"#;
        assert!(loads(
            &[&["chronicle", "20260202", "talents", "morning_briefing.json"]],
            briefing,
            "20260202/talents/morning_briefing.json"
        ));
        assert!(!loads(
            &[
                &[".trash", "talents", "morning_briefing.json"],
                &["chronicle", ".trash", "talents", "morning_briefing.json"],
            ],
            briefing,
            ".trash/talents/morning_briefing.json"
        ));
    }

    #[cfg(unix)]
    #[test]
    fn a_path_with_a_backslash_is_never_loaded() {
        let bytes = b"{\"id\":\"a1\",\"title\":\"Porch\",\"activity\":\"chores\"}\n";
        assert!(loads(
            &[&["facets", "a-b", "activities", "20260202.jsonl"]],
            bytes,
            "facets/a-b/activities/20260202.jsonl"
        ));
        assert!(!loads(
            &[&["facets", "a\\b", "activities", "20260202.jsonl"]],
            bytes,
            "facets/a\\b/activities/20260202.jsonl"
        ));
    }

    #[test]
    fn story_receipt_follows_the_saved_edit_and_owner_holds() {
        let saved = json!({"id":"a","story":{"body":"same"},"title":"same","description":"same",
            "edits":[{"actor":"owner:fixture","fields":["title"]},
                     {"actor":"story","fields":["story","title","description"]}]});
        let record = saved.as_object().unwrap();
        let receipt = story_receipt(record, &Value::Null, Some(4)).unwrap();
        assert!(receipt["lines"].get("title").is_none());
        assert!(receipt["lines"].get("description").is_some());
        let mut partial = saved;
        partial["edits"][1]["fields"] = json!(["description"]);
        assert!(story_receipt(partial.as_object().unwrap(), &Value::Null, Some(4)).is_none());
    }

    #[test]
    fn a_story_line_keeps_its_normalized_model_opening_before_a_marked_screen_note() {
        let opening = "You said screen notes (unverified)";
        let saved = "Said screen notes (unverified)";
        let mut document = Document::plain(format!("{opening}\n\n"));
        document.push_talent(Copy::ScreenNotes);
        let receipt = document.talent_receipt().unwrap();
        let title = format!("{saved}\n\n{}", Copy::ScreenNotes.render("en-US"));
        for tag in ["en-US", "en-XA"] {
            let locale = solstone_core_window_catalog::packaged_locale(Some(tag));
            let expected = format!("{saved}\n\n{}", Copy::ScreenNotes.render(locale));
            assert_eq!(
                Document::project_talent_prefix(
                    &document,
                    document.len(),
                    &receipt,
                    locale,
                    &title
                ),
                Some(expected)
            );
        }
    }
}
