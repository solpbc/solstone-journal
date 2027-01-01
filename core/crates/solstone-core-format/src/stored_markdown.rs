// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Source-English Markdown with presentation identities for the words supplied by its writer.

pub mod body_day;
pub mod body_summary;
pub mod imported;
pub mod location_day;
pub mod week;

use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{
    AtomicWriteOptions, JournalRoot, atomic_replace, create_directory_with_mode,
    media::MediaDirectory,
};
const ENGLISH: &str = solstone_core_cli_copy::ENGLISH;
pub const MAX_RECEIPT: usize = 1 << 20;

/// List items kept apart so each reader joins them with its own separator.
/// Receipts saved before items were kept apart hold one joined range instead.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TextList<T = String> {
    Items(Vec<T>),
    Joined(T),
}

impl TextList<String> {
    #[must_use]
    pub fn from_items(mut items: Vec<String>) -> Option<Self> {
        match items.len() {
            0 => None,
            1 => Some(Self::Joined(items.pop().expect("single item"))),
            _ => Some(Self::Items(items)),
        }
    }

    #[must_use]
    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::Items(items) => solstone_core_window_catalog::list(locale, items),
            Self::Joined(text) => text.clone(),
        }
    }
}

impl<T> TextList<T> {
    pub(crate) fn map_text<U>(&self, f: &mut impl FnMut(&T) -> Option<U>) -> Option<TextList<U>> {
        match self {
            Self::Items(items) => {
                if items.is_empty() {
                    return None;
                }
                let mapped = items.iter().map(f).collect::<Option<Vec<_>>>()?;
                Some(TextList::Items(mapped))
            }
            Self::Joined(text) => Some(TextList::Joined(f(text)?)),
        }
    }
}

pub fn screen_extraction_bound_note(locale: &str) -> String {
    solstone_core_cli_copy::render_for(locale, "journal.cli.describe.stored.note.bounded", &[])
}

/// Bind only the suffix that this writer added, retaining the original Markdown for raw readers.
pub fn set_screen_extraction(
    row: &mut serde_json::Value,
    category: &str,
    value: serde_json::Value,
    bounded: bool,
) {
    if let Some(receipts) = row
        .get_mut("bounded_extractions")
        .and_then(serde_json::Value::as_object_mut)
    {
        receipts.remove(category);
    }
    if bounded && let Some(text) = value.as_str() {
        if !row
            .get("bounded_extractions")
            .is_some_and(serde_json::Value::is_object)
        {
            row["bounded_extractions"] = serde_json::json!({});
        }
        row["bounded_extractions"][category] =
            format!("{:x}", Sha256::digest(text.as_bytes())).into();
    }
    row["content"][category] = value;
}

pub fn project_screen_extractions(
    row: &mut serde_json::Map<String, serde_json::Value>,
    locale: &str,
) {
    if locale == ENGLISH {
        return;
    }
    let Some(serde_json::Value::Object(receipts)) = row.remove("bounded_extractions") else {
        return;
    };
    let Some(content) = row
        .get_mut("content")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };
    let note = screen_extraction_bound_note(ENGLISH);
    let shown = screen_extraction_bound_note(locale);
    for (category, digest) in receipts {
        let Some(serde_json::Value::String(text)) = content.get_mut(&category) else {
            continue;
        };
        if text.ends_with(&note)
            && text[..text.len() - note.len()].ends_with("\n\n")
            && digest.as_str() == Some(format!("{:x}", Sha256::digest(text.as_bytes())).as_str())
        {
            text.truncate(text.len() - note.len());
            text.push_str(&shown);
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "message", rename_all = "snake_case")]
pub enum Message<T = String> {
    LocationDay {
        copy: Box<location_day::Copy<T>>,
    },
    Talent {
        copy: crate::talent_display::Copy<T>,
    },
    BodyDay {
        copy: body_day::Copy<T>,
    },
    BodySummary {
        copy: Box<body_summary::Copy<T>>,
    },
    Imported {
        copy: Box<imported::Copy<T>>,
    },
    WeekMemories {
        count: usize,
    },
    WeekEmpty,
    WeekSaid,
    WeekSource,
    WeekDate {
        date: jiff::civil::Date,
    },
    NoteSource {
        path: T,
    },
    NoteEdited,
    NoteRenamed {
        path: T,
    },
    NoteRemoved,
    NoteRemovedFromFolder,
    NoteRemovedWords {
        count: usize,
    },
    Topics,
    Quotes,
    Objects,
    Entities,
    Entity {
        kind: T,
        name: T,
        role: T,
        source: T,
        context: T,
    },
    PartialInput,
    PartialCounts {
        details: T,
    },
    PartialStory,
    TerminalNotice,
    ScreenOcrNotice,
    ScreenOcrHeading {
        offset_ms: i64,
        category: T,
    },
    TerminalClock {
        offset_ms: i64,
    },
    Speaker {
        number: serde_json::Number,
    },
    Object {
        class: T,
        frames: usize,
        photos: usize,
        most: usize,
    },
}

impl<T> Message<T> {
    fn map_text<U>(&self, mut f: impl FnMut(&T) -> Option<U>) -> Option<Message<U>> {
        Some(match self {
            Self::LocationDay { copy } => Message::LocationDay {
                copy: Box::new(copy.map_text(f)?),
            },
            Self::Talent { copy } => Message::Talent {
                copy: copy.map_text(f)?,
            },
            Self::BodyDay { copy } => Message::BodyDay {
                copy: copy.map_text(f)?,
            },
            Self::BodySummary { copy } => Message::BodySummary {
                copy: Box::new(copy.map_text(f)?),
            },
            Self::Imported { copy } => Message::Imported {
                copy: Box::new(copy.map_text(f)?),
            },
            Self::WeekMemories { count } => Message::WeekMemories { count: *count },
            Self::WeekEmpty => Message::WeekEmpty,
            Self::WeekSaid => Message::WeekSaid,
            Self::WeekSource => Message::WeekSource,
            Self::WeekDate { date } => Message::WeekDate { date: *date },
            Self::NoteSource { path } => Message::NoteSource { path: f(path)? },
            Self::NoteEdited => Message::NoteEdited,
            Self::NoteRenamed { path } => Message::NoteRenamed { path: f(path)? },
            Self::NoteRemoved => Message::NoteRemoved,
            Self::NoteRemovedFromFolder => Message::NoteRemovedFromFolder,
            Self::NoteRemovedWords { count } => Message::NoteRemovedWords { count: *count },
            Self::Topics => Message::Topics,
            Self::Quotes => Message::Quotes,
            Self::Objects => Message::Objects,
            Self::Entities => Message::Entities,
            Self::PartialInput => Message::PartialInput,
            Self::PartialStory => Message::PartialStory,
            Self::ScreenOcrNotice => Message::ScreenOcrNotice,
            Self::ScreenOcrHeading {
                offset_ms,
                category,
            } => Message::ScreenOcrHeading {
                offset_ms: *offset_ms,
                category: f(category)?,
            },
            Self::TerminalNotice => Message::TerminalNotice,
            Self::Speaker { number } => Message::Speaker {
                number: number.clone(),
            },
            Self::TerminalClock { offset_ms } => Message::TerminalClock {
                offset_ms: *offset_ms,
            },
            Self::PartialCounts { details } => Message::PartialCounts {
                details: f(details)?,
            },
            Self::Object {
                class,
                frames,
                photos,
                most,
            } => Message::Object {
                class: f(class)?,
                frames: *frames,
                photos: *photos,
                most: *most,
            },
            Self::Entity {
                kind,
                name,
                role,
                source,
                context,
            } => Message::Entity {
                kind: f(kind)?,
                name: f(name)?,
                role: f(role)?,
                source: f(source)?,
                context: f(context)?,
            },
        })
    }
}

impl Message {
    pub fn render(&self, locale: &str) -> String {
        self.render_at(locale, None)
    }

    /// Whether `text` is this message as the journal saved it: in today's
    /// English, or in the English of a notice reworded since.
    fn wrote(&self, text: &str) -> bool {
        if let Self::Talent { copy } = self
            && copy.earlier().is_some_and(|earlier| text == earlier)
        {
            return true;
        }
        let earlier = match self {
            Self::ScreenOcrNotice => {
                "text recognized from your screens. it may contain recognition errors. this says what was visible, not what you read, typed or did. masking passwords and other secrets is best effort; your redaction rules do not apply."
            }
            Self::TerminalNotice => {
                "text shown in your terminal. this says what was visible, not what you read, typed or did. masking passwords and other secrets is best effort; your redaction rules do not apply."
            }
            _ => "",
        };
        !text.is_empty() && (text == earlier || text == self.render(ENGLISH))
    }

    // Render private-use marks in place of the writer's string slots. The English
    // template determines each range even when an owner value repeats another slot
    // or contains private-use characters (owner strings never enter `tagged`).
    fn bind_fields(&self, source: &str) -> Option<Message<std::ops::Range<usize>>> {
        const FIELD_MARK: u32 = 0xf0000;
        const MAX_FIELD_MARK: u32 = 0xffffd;
        let mut values = Vec::new();
        let tagged = self
            .map_text(|text| {
                let id = u32::try_from(values.len()).ok()?;
                let mark = FIELD_MARK
                    .checked_add(id)
                    .filter(|m| *m <= MAX_FIELD_MARK)?;
                values.push(text.clone());
                Some(char::from_u32(mark)?.to_string())
            })?
            .render(ENGLISH);
        let mut ranges = vec![None; values.len()];
        let mut offset = 0;
        for c in tagged.chars() {
            let next = if let Some(id) = (c as u32)
                .checked_sub(FIELD_MARK)
                .and_then(|id| usize::try_from(id).ok())
                .filter(|id| *id < values.len())
            {
                if ranges[id].is_some() {
                    return None;
                }
                let value = &values[id];
                if !source.get(offset..)?.starts_with(value) {
                    return None;
                }
                let next = offset + value.len();
                ranges[id] = Some(offset..next);
                next
            } else {
                if !source.get(offset..)?.starts_with(c) {
                    return None;
                }
                offset + c.len_utf8()
            };
            offset = next;
        }
        if offset != source.len() {
            return None;
        }
        let mut ranges = ranges.into_iter();
        self.map_text(|_| ranges.next()?)
    }
    fn owner_entity(&self) -> Option<String> {
        let Self::Entity {
            kind,
            name,
            role,
            source,
            context,
        } = self
        else {
            return None;
        };
        if !matches!(
            kind.as_str(),
            "Person" | "Company" | "Project" | "Tool" | "Place"
        ) || ![role, source]
            .iter()
            .all(|s| s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
        {
            return None;
        }
        Some(if context.is_empty() {
            name.clone()
        } else {
            format!("{name} — {context}")
        })
    }

    fn render_at(&self, locale: &str, segment: Option<&str>) -> String {
        match self {
            Self::LocationDay { copy } => copy.render(locale),
            Self::BodyDay { copy } => copy.render(locale),
            Self::BodySummary { copy } => copy.render(locale),
            Self::Imported { copy } => copy.render(locale),
            Self::WeekMemories { count } => solstone_core_window_catalog::render(
                locale,
                "journal.window.home.week.intro.memories",
                &[
                    (
                        "quantity",
                        solstone_core_window_catalog::Value::Cardinal(*count as i64),
                    ),
                    (
                        "count",
                        solstone_core_window_catalog::Value::String(&count.to_string()),
                    ),
                ],
            ),
            Self::WeekEmpty => {
                solstone_core_window_catalog::text(locale, "journal.window.home.week.intro.empty")
            }
            Self::WeekSaid => {
                solstone_core_window_catalog::text(locale, "journal.window.home.week.said.heading")
            }
            Self::WeekSource => {
                solstone_core_window_catalog::text(locale, "journal.window.home.week.source.link")
            }
            Self::WeekDate { date } => week::date_heading(*date, locale),
            Self::Talent { copy } => copy.render(locale),
            Self::NoteSource { path } => solstone_core_window_catalog::strings(
                locale,
                "journal.window.notes.transcript.source",
                [("path", path)],
            ),
            Self::NoteEdited => {
                solstone_core_window_catalog::text(locale, "journal.window.notes.transcript.edited")
            }
            Self::NoteRenamed { path } => solstone_core_window_catalog::strings(
                locale,
                "journal.window.notes.transcript.renamed",
                [("path", path)],
            ),
            Self::NoteRemoved => solstone_core_window_catalog::text(
                locale,
                "journal.window.notes.transcript.removed",
            ),
            Self::NoteRemovedFromFolder => solstone_core_window_catalog::text(
                locale,
                "journal.window.notes.transcript.removed.folder",
            ),
            Self::NoteRemovedWords { count } => solstone_core_window_catalog::render(
                locale,
                "journal.window.notes.transcript.removed.words",
                &[
                    (
                        "quantity",
                        solstone_core_window_catalog::Value::Cardinal(*count as i64),
                    ),
                    (
                        "count",
                        solstone_core_window_catalog::Value::String(&count.to_string()),
                    ),
                ],
            ),
            Self::Topics => {
                solstone_core_cli_copy::render_for(locale, "journal.cli.think.markdown.topics", &[])
            }
            Self::Quotes => {
                solstone_core_cli_copy::render_for(locale, "journal.cli.think.markdown.quotes", &[])
            }
            Self::Objects => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.markdown.objects",
                &[],
            ),
            Self::Entities => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.markdown.entities",
                &[],
            ),
            Self::Entity {
                kind,
                name,
                role,
                source,
                context,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.markdown.entity",
                [
                    ("kind", &(kind)),
                    ("name", &(name)),
                    ("role", &(role)),
                    ("source", &(source)),
                    ("context", &(context)),
                ],
            ),
            Self::PartialCounts { details } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.markdown.partial.counts",
                [("details", &(details))],
            ),
            Self::PartialInput => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.markdown.partial.input",
                &[],
            ),
            Self::PartialStory => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.markdown.partial.story",
                &[],
            ),
            Self::ScreenOcrNotice => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.describe.stored.note.ocr",
                &[],
            ),
            Self::ScreenOcrHeading {
                offset_ms,
                category,
            } => {
                let clock = segment
                    .and_then(|s| crate::content::screen_text::screen_text_clock(s, *offset_ms))
                    .unwrap_or_else(|| crate::content::screen_text::screen_text_minute(*offset_ms));
                let label = if locale == ENGLISH {
                    None
                } else if category == "unknown" {
                    Some(solstone_core_window_catalog::text(
                        locale,
                        "journal.window.shared.status.pane.visible.text.unknown",
                    ))
                } else {
                    solstone_core_window_catalog::screen_category_label(locale, category)
                };
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.describe.stored.ocr.heading",
                    [
                        ("clock", &clock),
                        ("category", &label.as_deref().unwrap_or(category)),
                    ],
                )
            }
            Self::TerminalNotice => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.markdown.terminal.notice",
                &[],
            ),
            Self::TerminalClock { offset_ms } => {
                let clock = segment
                    .and_then(|s| crate::content::screen_text::screen_text_clock(s, *offset_ms))
                    .unwrap_or_else(|| crate::content::screen_text::screen_text_minute(*offset_ms));
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.think.markdown.terminal.clock",
                    [("clock", &clock)],
                )
            }
            Self::Speaker { number } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.markdown.speaker",
                [("number", &(number))],
            ),
            Self::Object {
                class,
                frames,
                photos,
                most,
            } => match (*frames, *photos) {
                (_, 0) => {
                    if *most > 1 {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.markdown.object.frames.maximum",
                            &[
                                (
                                    "frames",
                                    solstone_core_cli_copy::Value::Cardinal((*frames) as i64),
                                ),
                                ("class", solstone_core_cli_copy::Value::String(class)),
                                (
                                    "most",
                                    solstone_core_cli_copy::Value::String(&(*most).to_string()),
                                ),
                            ],
                        )
                    } else {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.markdown.object.frames",
                            &[
                                (
                                    "frames",
                                    solstone_core_cli_copy::Value::Cardinal((*frames) as i64),
                                ),
                                ("class", solstone_core_cli_copy::Value::String(class)),
                            ],
                        )
                    }
                }
                (0, _) => {
                    if *most > 1 {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.markdown.object.photos.maximum",
                            &[
                                (
                                    "photos",
                                    solstone_core_cli_copy::Value::Cardinal((*photos) as i64),
                                ),
                                ("class", solstone_core_cli_copy::Value::String(class)),
                                (
                                    "most",
                                    solstone_core_cli_copy::Value::String(&(*most).to_string()),
                                ),
                            ],
                        )
                    } else {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.markdown.object.photos",
                            &[
                                (
                                    "photos",
                                    solstone_core_cli_copy::Value::Cardinal((*photos) as i64),
                                ),
                                ("class", solstone_core_cli_copy::Value::String(class)),
                            ],
                        )
                    }
                }
                (_, _) => {
                    if *most > 1 {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.markdown.object.both.maximum",
                            &[
                                (
                                    "frames",
                                    solstone_core_cli_copy::Value::Cardinal((*frames) as i64),
                                ),
                                (
                                    "photos",
                                    solstone_core_cli_copy::Value::Cardinal((*photos) as i64),
                                ),
                                ("class", solstone_core_cli_copy::Value::String(class)),
                                (
                                    "most",
                                    solstone_core_cli_copy::Value::String(&(*most).to_string()),
                                ),
                            ],
                        )
                    } else {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.think.markdown.object.both",
                            &[
                                (
                                    "frames",
                                    solstone_core_cli_copy::Value::Cardinal((*frames) as i64),
                                ),
                                (
                                    "photos",
                                    solstone_core_cli_copy::Value::Cardinal((*photos) as i64),
                                ),
                                ("class", solstone_core_cli_copy::Value::String(class)),
                            ],
                        )
                    }
                }
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
struct Span<T = String> {
    start: usize,
    end: usize,
    copy: Message<T>,
}

#[derive(Serialize, Deserialize)]
struct Receipt<T = String> {
    version: u8,
    source_sha256: String,
    spans: Vec<Span<T>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    text: String,
    spans: Vec<Span>,
}

impl std::fmt::Display for Document {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.text)
    }
}

impl std::ops::Deref for Document {
    type Target = str;
    fn deref(&self) -> &str {
        &self.text
    }
}

impl Document {
    pub fn plain(text: String) -> Self {
        Self {
            text,
            spans: Vec::new(),
        }
    }
    pub fn push_str(&mut self, value: &str) {
        self.text.push_str(value)
    }
    /// Resume an existing stored Markdown file for appending: carry forward its
    /// verified spans when a matching receipt is present, or preserve the prior
    /// bytes as untagged literal text otherwise.
    #[must_use]
    pub fn resume_existing(root: &Path, path: &Path, existing_text: String) -> Self {
        if let Some(retained) = directory(root, path)
            && let Some(limit) = existing_text.len().checked_add(65536)
            && let Some((disk_source, receipt)) = read_document(root, retained, path, limit, None)
            && disk_source == existing_text
            && receipt.valid(&disk_source)
        {
            return Self {
                text: existing_text,
                spans: receipt.spans,
            };
        }
        Self::plain(existing_text)
    }
    pub fn push_document(&mut self, document: &Self) {
        self.push_prefix(document, document.len());
    }
    pub(crate) fn push_prefix(&mut self, document: &Self, end: usize) {
        let offset = self.text.len();
        self.text.push_str(&document.text[..end]);
        self.spans.extend(
            document
                .spans
                .iter()
                .take_while(|span| span.end <= end)
                .map(|span| Span {
                    start: offset + span.start,
                    end: offset + span.end,
                    copy: span.copy.clone(),
                }),
        );
    }
    pub fn append(&mut self, other: &Self) {
        self.push_prefix(other, other.len());
    }

    pub fn push_talent(&mut self, copy: crate::talent_display::Copy) {
        self.push_message(Message::Talent { copy });
    }

    pub fn talent_receipt(&self) -> Option<serde_json::Value> {
        serde_json::from_slice(&self.display_receipt_bytes().ok()??).ok()
    }

    pub(crate) fn project_talent(
        source: &str,
        value: &serde_json::Value,
        locale: &str,
        accepts: impl Fn(&crate::talent_display::Copy<std::ops::Range<usize>>) -> bool,
    ) -> Option<String> {
        let receipt: Receipt<std::ops::Range<usize>> =
            serde_json::from_value(value.clone()).ok()?;
        if !receipt
            .spans
            .iter()
            .all(|span| matches!(&span.copy, Message::Talent { copy } if accepts(copy)))
        {
            return None;
        }
        receipt.resolve(source)?.render(source, locale, None)
    }

    /// How much of `source` an activity's line can take. A run of quotations from
    /// people the journal can't place reads on in the Story, and the line stops
    /// after the second one.
    #[must_use]
    pub fn activity_line_source<'a>(source: &'a str, receipt: &serde_json::Value) -> &'a str {
        const KEPT: usize = 2;
        use crate::talent_display::Copy;
        serde_json::from_value::<Receipt<std::ops::Range<usize>>>(receipt.clone())
            .ok()
            .and_then(|receipt| receipt.resolve(source))
            .and_then(|receipt| {
                receipt.spans.into_iter().find_map(|span| {
                    let Message::Talent {
                        copy: Copy::SomeoneSaid { mut quotes },
                    } = span.copy
                    else {
                        return None;
                    };
                    if quotes.len() <= KEPT {
                        return None;
                    }
                    quotes.truncate(KEPT);
                    let kept = Copy::SomeoneSaid { quotes }.render(ENGLISH);
                    source.get(..span.start + kept.len())
                })
            })
            .unwrap_or(source)
    }

    pub(crate) fn project_talent_prefix(
        source: &str,
        end: usize,
        value: &serde_json::Value,
        locale: &str,
        line: &str,
    ) -> Option<String> {
        let receipt: Receipt<std::ops::Range<usize>> =
            serde_json::from_value(value.clone()).ok()?;
        let receipt = receipt.resolve(source)?;
        if !receipt.valid(source) || !source.is_char_boundary(end) || end > source.len() {
            return None;
        }
        let first = receipt.spans.first()?.start;
        if first >= end {
            return None;
        }
        // A model opening can precede a typed screen-note heading. Its saved
        // activity line may omit its subject or auxiliary. Copy that published
        // opening verbatim up to the first writer-attributed byte position.
        let (mut projected, mut cursor) = if first > 0 {
            let source_suffix = source.get(first..end)?;
            (line.strip_suffix(source_suffix)?.to_owned(), first)
        } else {
            (String::new(), 0)
        };
        let compact_owner = first == 0 && source.get(..end)? != line;
        for span in receipt.spans.iter().take_while(|span| span.start < end) {
            let Message::Talent { copy } = &span.copy else {
                return None;
            };
            projected.push_str(source.get(cursor..span.start)?);
            if span.end <= end {
                projected.push_str(&copy.line(locale, compact_owner && span.start == 0));
                cursor = span.end;
            } else {
                // An opening sentence may end inside a verbatim quotation. Render only the
                // part that reached the card; the rest of the quotation belongs to the Story.
                let mut short = copy.clone();
                use crate::talent_display::Copy;
                let quote = match &mut short {
                    Copy::OwnerMessage { quote, .. }
                    | Copy::AgentMessage { quote, .. }
                    | Copy::OwnerSpeech { quote }
                    | Copy::NamedSpeech { quote, .. }
                    | Copy::UnknownSpeech { quote }
                    | Copy::NumberedSpeech { quote, .. } => quote,
                    // A line may also end between two quotations of one run.
                    Copy::SomeoneSaid { quotes } => {
                        let stop = end - span.start;
                        let Message::Talent {
                            copy: Copy::SomeoneSaid { quotes: places },
                        } = span.copy.bind_fields(source.get(span.start..span.end)?)?
                        else {
                            return None;
                        };
                        let last = places.iter().rposition(|place| place.start <= stop)?;
                        let place = &places[last];
                        if stop > place.end + 1 {
                            return None;
                        }
                        quotes.truncate(last + 1);
                        quotes[last].truncate(stop.min(place.end) - place.start);
                        projected.push_str(&short.render(locale));
                        cursor = end;
                        continue;
                    }
                    _ => return None,
                };
                let quote_end = span.end.checked_sub(1)?;
                let quote_start = quote_end.checked_sub(quote.len())?;
                if !(quote_start..=quote_end).contains(&end) {
                    return None;
                }
                quote.truncate(end - quote_start);
                projected.push_str(&short.line(locale, compact_owner && span.start == 0));
                cursor = end;
            }
        }
        projected.push_str(source.get(cursor..end)?);
        Some(projected)
    }

    pub fn push_screen_line(&mut self, line: &str) {
        crate::content::screen_text::append_screen_text_line(&mut self.text, line);
    }
    pub fn push_message(&mut self, copy: Message) {
        let start = self.text.len();
        self.text.push_str(&copy.render(ENGLISH));
        self.spans.push(Span {
            start,
            end: self.text.len(),
            copy,
        });
    }
    pub fn push_imported(&mut self, copy: imported::Copy) {
        self.push_message(Message::Imported {
            copy: Box::new(copy),
        });
    }
    pub fn push_body_summary(&mut self, copy: body_summary::Copy) {
        self.push_message(Message::BodySummary {
            copy: Box::new(copy),
        });
    }
    pub(crate) fn render_from(&self, start: usize, locale: &str) -> String {
        let mut out = String::with_capacity(self.text.len() - start);
        let mut end = start;
        for span in self.spans.iter().filter(|span| span.start >= start) {
            out.push_str(&self.text[end..span.start]);
            out.push_str(&span.copy.render(locale));
            end = span.end;
        }
        out.push_str(&self.text[end..]);
        out
    }
    pub fn into_text(self) -> String {
        self.text
    }
    pub fn truncate(&mut self, bytes: usize) {
        self.text.truncate(bytes);
        self.spans.retain(|span| span.end <= bytes);
    }

    /// A missing or torn companion leaves the English document directly readable.
    pub fn save_display_receipt(&self, path: &Path) -> std::io::Result<()> {
        let receipt_path = display_receipt_path(path);
        if let Some(bytes) = self.display_receipt_bytes()? {
            atomic_replace(&receipt_path, &bytes, AtomicWriteOptions::default())
                .map_err(std::io::Error::other)
        } else {
            match std::fs::remove_file(receipt_path) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                result => result,
            }
        }
    }

    /// Save a display receipt with private permissions (`0o700` dir, `0o600` file),
    /// creating the receipt parent directory if needed.
    pub fn save_display_receipt_private(&self, path: &Path) -> std::io::Result<()> {
        let receipt_path = display_receipt_path(path);
        if let Some(bytes) = self.display_receipt_bytes()? {
            if let Some(parent) = receipt_path.parent() {
                create_directory_with_mode(parent, 0o700).map_err(std::io::Error::other)?;
            }
            atomic_replace(
                &receipt_path,
                &bytes,
                AtomicWriteOptions { mode: Some(0o600) },
            )
            .map_err(std::io::Error::other)
        } else {
            remove_display_receipt(path)
        }
    }

    pub fn display_receipt_bytes(&self) -> std::io::Result<Option<Vec<u8>>> {
        if self.spans.is_empty() {
            return Ok(None);
        }
        let spans = self
            .spans
            .iter()
            .map(|span| {
                let field = self.text.get(span.start..span.end)?;
                let copy = span.copy.bind_fields(field)?;
                Some(Span {
                    start: span.start,
                    end: span.end,
                    copy,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "could not bind display fields",
                )
            })?;
        let receipt = Receipt {
            version: 1,
            source_sha256: format!("{:x}", Sha256::digest(self.text.as_bytes())),
            spans,
        };
        let bytes = serde_json::to_vec(&receipt).map_err(std::io::Error::other)?;
        if bytes.len() > MAX_RECEIPT {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "display receipt exceeds its read limit",
            ));
        }
        Ok(Some(bytes))
    }
}

impl Receipt {
    fn valid(&self, source: &str) -> bool {
        if self.version != 1
            || self.source_sha256 != format!("{:x}", Sha256::digest(source.as_bytes()))
        {
            return false;
        }
        let mut end = 0;
        for span in self.spans.iter() {
            if span.start < end
                || span.start >= span.end
                || matches!(&span.copy, Message::WeekMemories { count } if !(1..=7).contains(count))
                || matches!(&span.copy, Message::Object { frames, photos, .. }
                    if i32::try_from(*frames).is_err() || i32::try_from(*photos).is_err())
                || matches!(&span.copy, Message::NoteRemovedWords { count } if i32::try_from(*count).is_err())
                || !source
                    .get(span.start..span.end)
                    .is_some_and(|text| span.copy.wrote(text))
            {
                return false;
            }
            end = span.end;
        }
        true
    }

    fn render(&self, source: &str, locale: &str, segment: Option<&str>) -> Option<String> {
        if !self.valid(source) {
            return None;
        }
        let mut end = 0;
        let mut output = String::with_capacity(source.len());
        for span in self.spans.iter() {
            output.push_str(source.get(end..span.start)?);
            output.push_str(&span.copy.render_at(locale, segment));
            end = span.end;
        }
        output.push_str(source.get(end..)?);
        Some(output)
    }
}

pub fn project_file(
    root: &Path,
    path: &Path,
    displayed: &str,
    locale: &str,
    segment: Option<&str>,
) -> Option<String> {
    if locale == ENGLISH {
        return None;
    }
    let retained = directory(root, path)?;
    let (source, receipt) = read_document(
        root,
        retained,
        path,
        displayed.len().checked_add(65536)?,
        None,
    )?;
    let source = source.as_str();
    if displayed != source.trim() {
        return None;
    }
    Some(receipt.render(source, locale, segment)?.trim().to_owned())
}

/// Render the complete saved Markdown for a caller displaying a talent result.
pub fn project_talent_output(root: &Path, path: &Path, body: &str, locale: &str) -> Option<String> {
    if locale == ENGLISH {
        return None;
    }
    let (source, receipt) = read_document(root, directory(root, path)?, path, body.len(), None)?;
    if source != body {
        return None;
    }
    receipt.render(&source, locale, None)
}

pub fn project_sense_file(
    root: &Path,
    path: &Path,
    displayed: &str,
    locale: &str,
) -> Option<String> {
    if locale == ENGLISH {
        return None;
    }
    let retained = directory(root, path)?;
    let (source, receipt) = read_document(
        root,
        retained,
        path,
        displayed.len().checked_add(65536)?,
        None,
    )?;
    let source = source.as_str();
    if source.trim() != displayed || !receipt.valid(source) {
        return None;
    }
    let (heading, rows) = receipt.spans.split_first()?;
    if !matches!(heading.copy, Message::Entities)
        || source.get(..heading.start)? != "# "
        || !rows.iter().any(|row| row.copy.owner_entity().is_some())
    {
        return None;
    }
    let mut result = String::new();
    let mut end = heading.end;
    for span in rows {
        result.push_str(source.get(end..span.start)?);
        result.push_str(
            &span
                .copy
                .owner_entity()
                .unwrap_or_else(|| span.copy.render(locale)),
        );
        end = span.end;
    }
    result.push_str(source.get(end..)?);
    Some(result.trim().to_string())
}

fn directory(root: &Path, path: &Path) -> Option<Arc<MediaDirectory>> {
    let directory = path.parent()?.strip_prefix(root).ok()?;
    MediaDirectory::open(Arc::new(JournalRoot::open(root).ok()?), directory).ok()
}

impl Receipt<std::ops::Range<usize>> {
    fn resolve(self, source: &str) -> Option<Receipt> {
        if self.version != 1
            || self.source_sha256 != format!("{:x}", Sha256::digest(source.as_bytes()))
        {
            return None;
        }
        let mut previous = 0;
        let spans = self
            .spans
            .into_iter()
            .map(|span| {
                if span.start < previous || span.end <= span.start {
                    return None;
                }
                previous = span.end;
                let body = source.get(span.start..span.end)?;
                let mut remaining = body.len();
                let copy = span.copy.map_text(|range| {
                    let text = body.get(range.clone())?;
                    remaining = remaining.checked_sub(text.len())?;
                    Some(text.to_owned())
                })?;
                Some(Span {
                    start: span.start,
                    end: span.end,
                    copy,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Receipt {
            version: self.version,
            source_sha256: self.source_sha256,
            spans,
        })
    }
}

pub const NOTE_RECEIPT_DIR: &str = "talents";
pub const NOTE_RECEIPT_FILE: &str = "note_transcript.md.display";

pub const SEGMENT_TRANSCRIPT_FILES: &[&str] = &[
    crate::obsidian::NOTE_TRANSCRIPT_FILE,
    "document_transcript.md",
    "event_transcript.md",
    "image_transcript.md",
    "screenshot_transcript.md",
];

fn segment_transcript_name(source: &Path) -> Option<&str> {
    let name = source.file_name()?.to_str()?;
    SEGMENT_TRANSCRIPT_FILES.contains(&name).then_some(name)
}

/// Remove an existing display receipt before replacing its source document.
pub fn remove_display_receipt(source: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(display_receipt_path(source)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// When an imported image or screenshot transcript has a verified display receipt,
/// report whether the writer recorded an unavailable model description without
/// relying on English prefix sniffing.
#[must_use]
pub fn imported_image_description_is_unavailable(
    root: &Path,
    path: &Path,
    source: &str,
) -> Option<bool> {
    let retained = directory(root, path)?;
    let (disk_source, receipt) =
        read_document(root, retained, path, source.len().checked_add(65536)?, None)?;
    if disk_source != source || !receipt.valid(&disk_source) {
        return None;
    }
    let has_header = receipt.spans.iter().any(|span| {
        matches!(
            &span.copy,
            Message::Imported { copy }
                if matches!(copy.as_ref(), imported::Copy::ImageDescriptionHeader)
        )
    });
    if !has_header {
        return None;
    }
    Some(receipt.spans.iter().any(|span| {
        matches!(
            &span.copy,
            Message::Imported { copy }
                if matches!(copy.as_ref(), imported::Copy::ImageDescriptionUnavailable { .. })
        )
    }))
}

/// Device uploads accept flat file names. Keep segment transcript presentation metadata
/// in a journal-controlled directory rather than accepting an uploaded companion.
pub fn display_receipt_path(source: &Path) -> std::path::PathBuf {
    let sibling = source.with_extension("md.display");
    if let Some(name) = segment_transcript_name(source) {
        source
            .with_file_name(NOTE_RECEIPT_DIR)
            .join(format!("{name}.display"))
    } else {
        sibling
    }
}

/// A managed day document keeps its display metadata with the day's build records.
pub fn day_projection_receipt(root: &Path, path: &Path) -> Option<std::path::PathBuf> {
    let relative = path.strip_prefix(root.join("chronicle")).ok()?;
    let parent = relative.parent()?;
    if parent.parent()? != Path::new("") || !crate::segment::is_date_key(parent.to_str()?) {
        return None;
    }
    let name = match relative.file_name()?.to_str()? {
        "location.md" => "location.md.display",
        "body.md" => "body.md.display",
        _ => return None,
    };
    Some(path.parent()?.join("health").join(name))
}

/// A journal-written body import summary (`imports/<id>/summary.md`) keeps its
/// display metadata beside it inside the journal-owned import directory.
pub fn import_summary_receipt(root: &Path, path: &Path) -> Option<std::path::PathBuf> {
    let relative = path.strip_prefix(root).ok()?;
    let mut parts = relative.components();
    let std::path::Component::Normal(first) = parts.next()? else {
        return None;
    };
    let std::path::Component::Normal(_id) = parts.next()? else {
        return None;
    };
    let std::path::Component::Normal(file) = parts.next()? else {
        return None;
    };
    if parts.next().is_some() || first != "imports" || file != "summary.md" {
        return None;
    }
    Some(path.parent()?.join("summary.md.display"))
}

/// Locate the writer's receipt without accepting a companion supplied in a device upload.
pub fn talent_receipt_path(root: &Path, path: &Path) -> Option<std::path::PathBuf> {
    let relative = path.strip_prefix(root).ok()?;
    if let Some(receipt) = day_projection_receipt(root, path) {
        return Some(receipt);
    }
    if let Some(receipt) = import_summary_receipt(root, path) {
        return Some(receipt);
    }
    let mut hash = Sha256::new();
    for part in relative.components() {
        let std::path::Component::Normal(name) = part else {
            return None;
        };
        hash.update(name.to_str()?.as_bytes());
        hash.update([0]);
    }
    if has_named_receipt(path) {
        Some(display_receipt_path(path))
    } else {
        Some(
            root.join("talents")
                .join(".display")
                .join(format!("{:x}.json", hash.finalize())),
        )
    }
}

fn read_receipt(
    retained: &MediaDirectory,
    path: &Path,
) -> Option<(Receipt<std::ops::Range<usize>>, String)> {
    let bytes = receipt_bytes(retained, path)?;
    let receipt = serde_json::from_slice(&bytes).ok()?;
    Some((receipt, format!("{:x}", Sha256::digest(&bytes))))
}

fn receipt_bytes(retained: &MediaDirectory, path: &Path) -> Option<Vec<u8>> {
    Some(
        retained
            .read_file_bounded(path.file_name()?, MAX_RECEIPT)
            .ok()??
            .bytes,
    )
}

fn read_document(
    root: &Path,
    retained: Arc<MediaDirectory>,
    path: &Path,
    limit: usize,
    expected_stamp: Option<&str>,
) -> Option<(String, Receipt)> {
    let receipt_path = talent_receipt_path(root, path)?;
    let companion = directory(root, &receipt_path)?;
    let (receipt, stamp) = read_receipt(&companion, &receipt_path)?;
    if expected_stamp.is_some_and(|expected| expected != stamp) {
        return None;
    }
    let day_receipt = day_projection_receipt(root, path);
    let summary_receipt = import_summary_receipt(root, path);
    let name = path.file_name()?.to_str()?;
    if !receipt.spans.iter().all(|span| match &span.copy {
        Message::LocationDay { .. } => day_receipt.is_some() && name == "location.md",
        Message::BodyDay { .. } => day_receipt.is_some() && name == "body.md",
        Message::BodySummary { .. } => summary_receipt.is_some() && name == "summary.md",
        Message::PartialInput => true,
        _ => day_receipt.is_none() && summary_receipt.is_none(),
    }) {
        return None;
    }
    let bytes = retained
        .read_file_bounded(path.file_name()?, limit)
        .ok()??;
    // Equal English bytes can have different provenance (e.g. a literal speaker name).
    // A writer invalidates the old receipt before publishing its replacement.
    if format!(
        "{:x}",
        Sha256::digest(receipt_bytes(&companion, &receipt_path)?)
    ) != stamp
    {
        return None;
    }
    let source = String::from_utf8(bytes.bytes).ok()?;
    let receipt = receipt.resolve(&source)?;
    Some((source, receipt))
}

pub fn is_display_document(path: &Path) -> bool {
    has_named_receipt(path) || path.extension().is_some_and(|extension| extension == "md")
}

pub fn has_named_receipt(path: &Path) -> bool {
    if segment_transcript_name(path).is_some() {
        return true;
    }
    path.parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == "talents")
        && matches!(
            path.file_name().and_then(|name| name.to_str()),
            Some(
                "activity.md"
                    | "topics.md"
                    | "objects.md"
                    | "sense.md"
                    | "sense.json"
                    | "screen_text.md"
            )
        )
}

/// Bind the derived index to the writer's exact presentation metadata and English source.
pub fn index_stamp(root: &Path, path: &Path, text: &str) -> Option<String> {
    if !is_display_document(path) {
        return None;
    }
    if path.file_name().is_some_and(|name| name == "sense.json") {
        return Some(format!("{:x}", Sha256::digest(text.as_bytes())));
    }
    let receipt_path = talent_receipt_path(root, path)?;
    let companion = directory(root, &receipt_path)?;
    let (receipt, stamp) = read_receipt(&companion, &receipt_path)?;
    (receipt.version == 1
        && receipt.source_sha256 == format!("{:x}", Sha256::digest(text.as_bytes())))
    .then_some(stamp)
}

/// The English chunk and its display are paired so an index hit can verify its exact text.
pub struct IndexedDisplay(Vec<(String, Option<String>)>);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisplayUse {
    Record,
    SearchExcerpt,
}

impl IndexedDisplay {
    pub fn get(&self, idx: i64, english: &str) -> Option<&str> {
        let (original, display) = self.0.get(usize::try_from(idx).ok()?)?;
        (original == english)
            .then_some(display.as_deref())
            .flatten()
    }

    pub fn load(
        root: &Path,
        rel: &str,
        stamp: &str,
        locale: &str,
        usage: DisplayUse,
    ) -> Option<Self> {
        if locale == ENGLISH {
            return None;
        }
        if !is_display_document(Path::new(rel)) {
            return None;
        }
        let path = crate::paths::resolve_journal_path(root, rel).ok()?;
        let retained = directory(root, &path)?;
        if path.file_name().is_some_and(|name| name == "sense.json") {
            let bytes = retained
                .read_file_bounded(path.file_name()?, 32 * 1024 * 1024)
                .ok()??;
            if format!("{:x}", Sha256::digest(&bytes.bytes)) != stamp {
                return None;
            }
            let (english, full, owner) = crate::content::sense_presentations(&bytes.bytes, locale)?;
            return Some(Self(vec![(
                english.trim().to_owned(),
                Some(if usage == DisplayUse::SearchExcerpt {
                    owner.unwrap_or(full)
                } else {
                    full
                }),
            )]));
        }
        let (source, receipt) =
            read_document(root, retained, &path, 32 * 1024 * 1024, Some(stamp))?;
        let source = source.as_str();
        if !receipt.valid(source) {
            return None;
        }
        if crate::content::screen_text::is_screen_text_path(rel) {
            let segment = crate::content::screen_text::screen_text_segment(rel);
            let mut start = 0;
            let mut spans = receipt.spans.iter().peekable();
            let mut result = Vec::new();
            for chunk in crate::content::screen_text::produce_screen_text_chunks(source).chunks {
                let end = start + chunk.content.len();
                let mut body = chunk.content.clone();
                let mut inside = Vec::new();
                while let Some(span) = spans.next_if(|span| span.start < end) {
                    if span.start < start || span.end > end {
                        continue;
                    }
                    if !span.copy.wrote(source.get(span.start..span.end)?) {
                        return None;
                    }
                    inside.push(span);
                }
                for span in inside.iter().rev() {
                    body.replace_range(
                        span.start - start..span.end - start,
                        &span.copy.render_at(locale, segment),
                    );
                }
                result.push((
                    chunk.content.trim().into(),
                    (!inside.is_empty()).then(|| body.trim().to_owned()),
                ));
                start = end;
            }
            return Some(Self(result));
        }

        // Carry the location of a writer's field through the same Markdown parser that
        // created the index. A one-character mark preserves the chunker's character budget.
        const MARK: u32 = 0xf0000;
        if source
            .chars()
            .any(|c| (MARK..=0xffffd).contains(&(c as u32)))
        {
            return None;
        }
        let mut tagged = String::with_capacity(source.len());
        let mut fields = Vec::new();
        let mut end = 0;
        for span in &receipt.spans {
            let field = source.get(span.start..span.end)?;
            if !span.copy.wrote(field) {
                return None;
            }
            let Some((offset, letter)) = find_mark_anchor(field) else {
                continue;
            };
            let id = u32::try_from(fields.len()).ok()?;
            let mark = MARK.checked_add(id)?;
            if mark > 0xffffd {
                return None;
            }
            let mark_char = char::from_u32(mark)?;
            tagged.push_str(source.get(end..span.start + offset)?);
            tagged.push(mark_char);
            end = span.start + offset + letter.len_utf8();
            fields.push((offset, letter, mark_char, field, &span.copy));
        }
        tagged.push_str(source.get(end..)?);
        let original = crate::chunker::format_markdown(source).chunks;
        let marked = crate::chunker::format_markdown(&tagged).chunks;
        if original.len() != marked.len() {
            return None;
        }
        let result = original
            .into_iter()
            .zip(marked)
            .map(|(original, marked)| {
                let mut restored = String::new();
                let mut substitutions = Vec::new();
                for ch in marked.markdown.chars() {
                    if let Some((offset, first, mark_char, field, copy)) = (ch as u32)
                        .checked_sub(MARK)
                        .and_then(|id| fields.get(id as usize))
                    {
                        substitutions.push((
                            restored.len(),
                            *offset,
                            *first,
                            *mark_char,
                            *field,
                            *copy,
                        ));
                        restored.push(*first);
                    } else {
                        restored.push(ch)
                    }
                }
                let english = original.markdown.trim().to_owned();
                if restored != original.markdown || substitutions.is_empty() {
                    return (english, None);
                }
                let names = usage == DisplayUse::SearchExcerpt
                    && path.file_name().is_some_and(|n| n == "sense.md")
                    && substitutions
                        .iter()
                        .any(|(_, _, _, _, _, m)| m.owner_entity().is_some());
                let mut next = restored.len();
                for (mark_pos, raw_offset, letter, mark_char, field, copy) in
                    substitutions.into_iter().rev()
                {
                    let mut display = if names { copy.owner_entity() } else { None }
                        .unwrap_or_else(|| copy.render(locale));
                    let strip_isolates = !field.contains(['\u{2068}', '\u{2069}']);
                    let raw_match = mark_pos.checked_sub(raw_offset).and_then(|start| {
                        let end = start.checked_add(field.len())?;
                        (end <= next && restored.get(start..end) == Some(field))
                            .then_some((start, end))
                    });
                    let (start, end) = if let Some((start, end)) = raw_match {
                        if field.starts_with('#')
                            && display.starts_with('\u{2068}')
                            && strip_isolates
                        {
                            display = strip_fluent_isolates(&display);
                        }
                        (start, end)
                    } else if matches!(
                        copy,
                        Message::Entity { .. }
                            | Message::LocationDay { .. }
                            | Message::BodyDay { .. }
                            | Message::BodySummary { .. }
                            | Message::Imported { .. }
                            | Message::NoteSource { .. }
                            | Message::NoteRenamed { .. }
                    ) {
                        // Indexing interprets Markdown in the original source slots.
                        // Apply the same parsing to this writer-identified field and
                        // locate the span's normalized bounds relative to its mark.
                        let mut tagged_field = String::with_capacity(field.len() + 4);
                        tagged_field.push_str(field.get(..raw_offset).unwrap_or_default());
                        tagged_field.push(mark_char);
                        tagged_field.push_str(
                            field
                                .get(raw_offset + letter.len_utf8()..)
                                .unwrap_or_default(),
                        );
                        let clean_display = if strip_isolates {
                            std::borrow::Cow::Owned(strip_fluent_isolates(&display))
                        } else {
                            std::borrow::Cow::Borrowed(display.as_str())
                        };
                        let Some((normalized_tagged, normalized_display)) =
                            normalize_for_index(copy, &tagged_field)
                                .zip(normalize_for_index(copy, clean_display.as_ref()))
                        else {
                            return (english, None);
                        };
                        let mut marks = normalized_tagged.match_indices(mark_char);
                        let Some((norm_offset, _)) = marks.next() else {
                            return (english, None);
                        };
                        if marks.next().is_some() {
                            return (english, None);
                        }
                        let mut normalized_field = String::with_capacity(normalized_tagged.len());
                        normalized_field.push_str(&normalized_tagged[..norm_offset]);
                        normalized_field.push(letter);
                        normalized_field
                            .push_str(&normalized_tagged[norm_offset + mark_char.len_utf8()..]);
                        let Some(start) = mark_pos.checked_sub(norm_offset) else {
                            return (english, None);
                        };
                        let Some(end) = start.checked_add(normalized_field.len()) else {
                            return (english, None);
                        };
                        if end > next || restored.get(start..end) != Some(normalized_field.as_str())
                        {
                            return (english, None);
                        }
                        display = normalized_display;
                        (start, end)
                    } else {
                        return (english, None);
                    };
                    if names
                        && matches!(copy, Message::Entities)
                        && restored.get(..start) == Some("# ")
                    {
                        restored.replace_range(..end, "");
                    } else {
                        restored.replace_range(start..end, &display);
                    }
                    next = start;
                }
                (english, Some(restored.trim().to_owned()))
            })
            .collect();
        Some(Self(result))
    }
}

fn strip_leading_block_markers(mut s: &str) -> usize {
    let orig_len = s.len();
    loop {
        let indent = s.bytes().take_while(|&b| b == b' ').count().min(3);
        let rest = &s[indent..];
        let bytes = rest.as_bytes();
        if bytes.first() == Some(&b'>') {
            let after = &rest[1..];
            let after = after
                .strip_prefix(' ')
                .or_else(|| after.strip_prefix('\t'))
                .unwrap_or(after);
            let trimmed_spaces = after.trim_start_matches([' ', '\t']);
            s = if trimmed_spaces.starts_with(['\n', '\r']) {
                trimmed_spaces.trim_start_matches([' ', '\t', '\n', '\r'])
            } else {
                after
            };
            continue;
        }
        if matches!(bytes.first(), Some(b'-' | b'*' | b'+')) {
            let after = &rest[1..];
            if after.is_empty() || after.starts_with([' ', '\t', '\n', '\r']) {
                s = after.trim_start_matches([' ', '\t', '\n', '\r']);
                continue;
            }
        }
        let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
        if (1..=9).contains(&digits) && matches!(bytes.get(digits), Some(b'.' | b')')) {
            let after = &rest[digits + 1..];
            if after.is_empty() || after.starts_with([' ', '\t', '\n', '\r']) {
                s = after.trim_start_matches([' ', '\t', '\n', '\r']);
                continue;
            }
        }
        break;
    }
    orig_len - s.len()
}

fn html_entity_len(s: &str) -> Option<usize> {
    let rest = s.strip_prefix('&')?;
    let semi = rest.find(';')?;
    let body = &rest[..semi];
    let valid = if let Some(num) = body.strip_prefix('#') {
        if let Some(hex) = num.strip_prefix(['x', 'X']) {
            (1..=6).contains(&hex.len()) && hex.bytes().all(|b| b.is_ascii_hexdigit())
        } else {
            (1..=7).contains(&num.len()) && num.bytes().all(|b| b.is_ascii_digit())
        }
    } else {
        (2..=32).contains(&body.len()) && body.bytes().all(|b| b.is_ascii_alphanumeric())
    };
    valid.then_some(1 + semi + 1)
}

fn find_mark_anchor(field: &str) -> Option<(usize, char)> {
    let mut i = strip_leading_block_markers(field);
    while i < field.len() {
        let rest = &field[i..];
        if let Some(len) = html_entity_len(rest) {
            i += len;
            continue;
        }
        let ch = rest.chars().next()?;
        if ch.is_alphanumeric() {
            return Some((i, ch));
        }
        i += ch.len_utf8();
    }
    None
}

fn strip_fluent_isolates(text: &str) -> String {
    text.chars()
        .filter(|&c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .collect()
}

fn normalize_for_index(copy: &Message, text: &str) -> Option<String> {
    let (line, strip_prefix) = match copy {
        Message::Entity { .. } | Message::BodyDay { .. } | Message::LocationDay { .. } => {
            (format!("- {text}"), None)
        }
        Message::Imported { copy }
            if matches!(copy.as_ref(), imported::Copy::EvernoteTaskDue { .. }) =>
        {
            (format!("- [ ] {text}"), Some("[ ] "))
        }
        _ => (text.to_owned(), None),
    };
    let mut chunks = crate::chunker::format_markdown(&line).chunks;
    if chunks.len() != 1 {
        return None;
    }
    let normalized = chunks.pop().unwrap().markdown;
    match strip_prefix {
        Some(prefix) => normalized.strip_prefix(prefix).map(str::to_owned),
        None => Some(normalized),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const REL: &str = "20260202/default/080000_60/talents/topics.md";
    fn file(root: &Path, rel: &str, doc: &Document) -> std::path::PathBuf {
        let path = root.join("chronicle").join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, doc.as_bytes()).unwrap();
        doc.save_display_receipt(&path).unwrap();
        path
    }

    /// Whether `rel` is loaded when it is stored, with its receipt, at `place`.
    fn loads(place: &[&str], rel: &str) -> bool {
        let root = tempfile::tempdir().unwrap();
        let mut doc = Document::plain("## ".into());
        doc.push_message(Message::Topics);
        doc.push_str("\n- porch\n");
        let path = place
            .iter()
            .fold(root.path().to_owned(), |path, part| path.join(part));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, doc.as_bytes()).unwrap();
        doc.save_display_receipt(&path).unwrap();
        let stamp = index_stamp(root.path(), &path, &doc).unwrap();
        IndexedDisplay::load(root.path(), rel, &stamp, "fr", DisplayUse::Record).is_some()
    }

    #[test]
    fn a_path_in_the_trash_is_never_loaded() {
        assert!(loads(
            &[
                "chronicle",
                "20260202",
                "desk",
                "080000_60",
                "talents",
                "topics.md"
            ],
            "20260202/desk/080000_60/talents/topics.md"
        ));
        assert!(!loads(
            &[".trash", "x", "files", "talents", "topics.md"],
            ".trash/x/files/talents/topics.md"
        ));
    }

    #[cfg(unix)]
    #[test]
    fn a_path_with_a_backslash_is_never_loaded() {
        let sense = r#"{"content_type":"meeting","activity_summary":"Reviewed the porch plan."}"#;
        let loads = |stream: &str| {
            let root = tempfile::tempdir().unwrap();
            let talents = ["chronicle", "20260202", stream, "080000_60", "talents"]
                .iter()
                .fold(root.path().to_owned(), |path, part| path.join(part));
            std::fs::create_dir_all(&talents).unwrap();
            let path = talents.join("sense.json");
            std::fs::write(&path, sense).unwrap();
            let stamp = index_stamp(root.path(), &path, sense).unwrap();
            let rel = format!("20260202/{stream}/080000_60/talents/sense.json");
            IndexedDisplay::load(root.path(), &rel, &stamp, "fr", DisplayUse::Record).is_some()
        };
        assert!(loads("a-b"));
        assert!(!loads("a\\b"));
    }

    #[test]
    fn indexed_and_file_readers_keep_literal_twins_and_require_matching_source_and_receipt() {
        let root = tempfile::tempdir().unwrap();
        let mut doc = Document::plain("## ".into());
        doc.push_message(Message::Topics);
        doc.push_str("\n- Topics\n## ");
        doc.push_message(Message::Quotes);
        doc.push_str("\n- ");
        doc.push_message(Message::Speaker { number: 2.into() });
        doc.push_str(": Speaker 2 said Topics.\n- Speaker 2: literal label.\n");
        let path = file(root.path(), REL, &doc);
        let stamp = index_stamp(root.path(), &path, &doc).unwrap();
        let private = "en-XA";
        let speaker = Message::Speaker { number: 2.into() }.render(private);
        let topics = Message::Topics.render(private);
        let projected = project_file(root.path(), &path, doc.trim(), private, None).unwrap();
        assert!(projected.contains(&format!("## {topics}\n- Topics")));
        assert!(projected.contains(&format!("- {speaker}: Speaker 2 said Topics.")));
        assert!(projected.contains("- Speaker 2: literal label."));
        let index =
            IndexedDisplay::load(root.path(), REL, &stamp, private, DisplayUse::Record).unwrap();
        let chunks = crate::chunker::format_markdown(&doc).chunks;
        assert_eq!(chunks.len(), 3);
        for (i, chunk) in chunks.iter().enumerate() {
            let shown = index.get(i as i64, &chunk.markdown).unwrap();
            if i == 0 {
                assert_eq!(shown, format!("## {topics}\n\nTopics"));
            }
            if i == 1 {
                assert!(shown.contains(&format!("{speaker}: Speaker 2 said Topics.")));
            }
            if i == 2 {
                assert!(shown.contains("Speaker 2: literal label."));
            }
            assert!(index.get(i as i64, "prior version").is_none());
        }
        let sibling = path.with_extension("md.display");
        let receipt = std::fs::read(&sibling).unwrap();
        let mut broken: serde_json::Value = serde_json::from_slice(&receipt).unwrap();
        broken["spans"][1]["start"] = 0.into();
        std::fs::write(&sibling, serde_json::to_vec(&broken).unwrap()).unwrap();
        assert!(project_file(root.path(), &path, doc.trim(), private, None).is_none());
        assert!(
            IndexedDisplay::load(root.path(), REL, &stamp, private, DisplayUse::Record).is_none()
        );
        std::fs::write(&sibling, receipt).unwrap();
        std::fs::write(&path, "different").unwrap();
        assert!(
            IndexedDisplay::load(root.path(), REL, &stamp, private, DisplayUse::Record).is_none()
        );
        assert!(project_file(root.path(), &path, "different", private, None).is_none());
        std::fs::remove_file(&sibling).unwrap();
        assert!(index_stamp(root.path(), &path, "different").is_none());
    }

    #[test]
    fn indexed_entities_match_the_markdown_chunker_with_empty_and_formatted_contexts() {
        let root = tempfile::tempdir().unwrap();
        let rel = "20260202/default/080000_60/talents/sense.md";
        let mut doc = Document::plain("# ".into());
        doc.push_message(Message::Entities);
        doc.push_str("\n");
        let mut rows = Vec::new();
        for (name, context) in [
            ("Ada (role=literal)", ""),
            ("**Notes**", "Talked about `Rust` and **Tools**"),
        ] {
            doc.push_str("\n- ");
            let row = Message::Entity {
                kind: "Person".into(),
                name: name.into(),
                role: "mentioned".into(),
                source: "transcript".into(),
                context: context.into(),
            };
            doc.push_message(row.clone());
            rows.push(row);
        }
        let path = file(root.path(), rel, &doc);
        let stamp = index_stamp(root.path(), &path, &doc).unwrap();
        let chunks = crate::chunker::format_markdown(&doc).chunks;
        assert_eq!(chunks.len(), 2);
        for usage in [DisplayUse::SearchExcerpt, DisplayUse::Record] {
            let file = IndexedDisplay::load(root.path(), rel, &stamp, "en-XA", usage).unwrap();
            for (i, (row, chunk)) in rows.iter().zip(&chunks).enumerate() {
                let shown = file.get(i as i64, &chunk.markdown).unwrap();
                if usage == DisplayUse::SearchExcerpt {
                    assert_eq!(
                        shown,
                        ["Ada (role=literal)", "Notes — Talked about Rust and Tools"][i]
                    );
                } else {
                    let expected = crate::chunker::format_markdown(&format!(
                        "# {}\n\n- {}",
                        Message::Entities.render("en-XA"),
                        row.render("en-XA")
                    ));
                    assert_eq!(shown, expected.chunks[0].markdown);
                }
            }
        }
    }

    #[test]
    fn english_keeps_its_existing_sense_excerpt_and_private_uses_the_writer_fields() {
        let root = tempfile::tempdir().unwrap();
        let mut doc = Document::plain("# ".into());
        doc.push_message(Message::Entities);
        doc.push_str("\n\n- ");
        doc.push_message(Message::Entity {
            kind: "Person".into(),
            name: "Ada (role=reader, source=notes) — Sam".into(),
            role: "mentioned".into(),
            source: "transcript".into(),
            context: "at lunch".into(),
        });
        let path = file(
            root.path(),
            "20260202/default/080000_60/talents/sense.md",
            &doc,
        );
        let english = project_sense_file(root.path(), &path, &doc, ENGLISH)
            .or_else(|| crate::content::owner_sense_text(&doc))
            .unwrap();
        assert_eq!(
            english,
            "- Ada — Sam (role=mentioned, source=transcript) — at lunch"
        );
        assert_eq!(
            project_sense_file(root.path(), &path, &doc, "en-XA").unwrap(),
            "- Ada (role=reader, source=notes) — Sam — at lunch"
        );
    }

    #[test]
    fn a_receipt_with_an_out_of_range_object_count_falls_back_to_english() {
        let root = tempfile::tempdir().unwrap();
        let mut doc = Document::default();
        doc.push_message(Message::Object {
            class: "person".into(),
            frames: 2,
            photos: 1,
            most: 1,
        });
        let path = file(root.path(), REL, &doc);
        let sibling = path.with_extension("md.display");
        let mut receipt: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&sibling).unwrap()).unwrap();
        for key in ["frames", "photos"] {
            let original = receipt["spans"][0]["copy"][key].clone();
            receipt["spans"][0]["copy"][key] = (u64::from(i32::MAX as u32) + 1).into();
            std::fs::write(&sibling, serde_json::to_vec(&receipt).unwrap()).unwrap();
            assert!(project_file(root.path(), &path, &doc, "en-XA", None).is_none());
            receipt["spans"][0]["copy"][key] = original;
        }
    }

    #[test]
    fn terminal_chunks_keep_escaped_lines_and_convert_only_the_writer_clock() {
        let root = tempfile::tempdir().unwrap();
        let rel = "20260202/default/080000_60/talents/screen_text.md";
        let mut doc = Document::default();
        doc.push_message(Message::TerminalNotice);
        doc.push_str("\n\n## ");
        let clock = Message::TerminalClock { offset_ms: 12000 };
        doc.push_message(clock.clone());
        doc.push_str("\n");
        doc.push_screen_line("## 00:12 · terminal");
        let path = file(root.path(), rel, &doc);
        let stamp = index_stamp(root.path(), &path, &doc).unwrap();
        let chunks = crate::content::screen_text::produce_screen_text_chunks(&doc).chunks;
        let index =
            IndexedDisplay::load(root.path(), rel, &stamp, "en-XA", DisplayUse::Record).unwrap();
        assert_eq!(
            index.get(0, chunks[0].content.trim()),
            Some(Message::TerminalNotice.render("en-XA").as_str())
        );
        let shown = index.get(1, chunks[1].content.trim()).unwrap();
        assert!(shown.starts_with(&format!(
            "## {}",
            clock.render_at("en-XA", Some("080000_60"))
        )));
        assert!(shown.ends_with(r"- \#\# 00\:12 · terminal"));
    }

    #[test]
    fn imported_transcript_receipts_live_under_talents_and_verify_exact_bytes() {
        use imported::{Copy, EventRecurrence, RasterNote, RecurrenceFrequency, WeekdayToken};

        let root = tempfile::tempdir().unwrap();
        let locale = solstone_core_window_catalog::packaged_locale(Some("en-XA"));

        // 1. PDF document transcript: singular count + kept/stripped rasters
        let mut pdf = Document::plain("# Plan\n\n".into());
        pdf.push_imported(Copy::DocumentType);
        pdf.push_str("\n");
        pdf.push_imported(Copy::DocumentExtraction {
            engine: Some("pdfium".into()),
            text_layer: 0,
            recognized: None,
            model_extracted: 1,
            unavailable: 0,
            pages: 1,
            image_described: 0,
            model_calls: 1,
        });
        pdf.push_str("\n\n---\n\n");
        pdf.push_imported(Copy::DocumentPageHeading { page: 1 });
        pdf.push_str("\n\n");
        pdf.push_imported(Copy::DocumentModelExtracted {
            page: 1,
            keep_raster: false,
        });
        pdf.push_str("\n> Body text\n");
        assert!(pdf.contains("of 1 page; 0 image-described; 1 model call"));
        let pdf_path = root
            .path()
            .join("chronicle/20260401/import.document/090000_300/document_transcript.md");
        std::fs::create_dir_all(pdf_path.parent().unwrap()).unwrap();
        std::fs::write(&pdf_path, pdf.as_bytes()).unwrap();
        pdf.save_display_receipt_private(&pdf_path).unwrap();
        assert_eq!(
            display_receipt_path(&pdf_path),
            pdf_path
                .parent()
                .unwrap()
                .join("talents/document_transcript.md.display")
        );
        assert!(index_stamp(root.path(), &pdf_path, &pdf).is_some());
        if locale != ENGLISH {
            let projected = project_file(root.path(), &pdf_path, pdf.trim(), locale, None).unwrap();
            assert_ne!(projected, pdf.trim());
            assert!(projected.contains("> Body text"));
        }

        // 2. Imported image transcript: receipt distinguishes generated vs unavailable
        let mut img_ok = Document::plain("# Photo\n\n".into());
        img_ok.push_imported(Copy::ImageType);
        img_ok.push_str("\n\n---\n\n");
        img_ok.push_imported(Copy::ImageDescriptionHeader);
        img_ok.push_str("\n> unavailable — printed sign in photo\n");
        let img_path = root
            .path()
            .join("chronicle/20260401/import.image/090500_300/image_transcript.md");
        std::fs::create_dir_all(img_path.parent().unwrap()).unwrap();
        std::fs::write(&img_path, img_ok.as_bytes()).unwrap();
        img_ok.save_display_receipt_private(&img_path).unwrap();
        assert_eq!(
            imported_image_description_is_unavailable(root.path(), &img_path, &img_ok),
            Some(false)
        );

        let mut img_unavail = Document::plain("# Photo\n\n".into());
        img_unavail.push_imported(Copy::ImageType);
        img_unavail.push_str("\n\n---\n\n");
        img_unavail.push_imported(Copy::ImageDescriptionHeader);
        img_unavail.push_str("\n");
        img_unavail.push_imported(Copy::ImageDescriptionUnavailable {
            reason: "no engine".into(),
        });
        img_unavail.push_str("\n");
        std::fs::write(&img_path, img_unavail.as_bytes()).unwrap();
        img_unavail.save_display_receipt_private(&img_path).unwrap();
        assert_eq!(
            imported_image_description_is_unavailable(root.path(), &img_path, &img_unavail),
            Some(true)
        );

        // 3. ICS calendar event transcript: singular repeat count + RasterNote check
        let mut ics = Document::plain("## Dentist\n".into());
        ics.push_imported(Copy::EventAllDay {
            date: "2026-04-01".into(),
            days: 1,
        });
        ics.push_str("\n");
        ics.push_imported(Copy::EventRepeats {
            recurrence: EventRecurrence {
                frequency: RecurrenceFrequency::Weekly,
                interval: 1,
                by_day: vec![WeekdayToken::Mon],
                by_nth_day: Vec::new(),
                by_month_day: None,
                by_month: Vec::new(),
                count: Some(1),
                until: Some("2026-05-01".into()),
            },
        });
        ics.push_str("\n");
        assert!(ics.contains("Repeats: weekly on Mon, 1 time, until 2026-05-01"));
        let ics_path = root
            .path()
            .join("chronicle/20260401/import.ics/091000_300/event_transcript.md");
        std::fs::create_dir_all(ics_path.parent().unwrap()).unwrap();
        std::fs::write(&ics_path, ics.as_bytes()).unwrap();
        ics.save_display_receipt_private(&ics_path).unwrap();
        assert!(index_stamp(root.path(), &ics_path, &ics).is_some());
        if locale != ENGLISH {
            let projected = project_file(root.path(), &ics_path, ics.trim(), locale, None).unwrap();
            assert_ne!(projected, ics.trim());
            assert!(projected.contains("## Dentist"));
        }

        // Verify DocumentPageTextUnavailable with RasterNote variants round-trips.
        let mut unavail = Document::default();
        unavail.push_imported(Copy::DocumentPageTextUnavailable {
            reason: "timeout".into(),
            raster: RasterNote::Preserved { page: 2 },
        });
        assert!(unavail.contains("pages/page-0002.png"));
        assert!(unavail.display_receipt_bytes().unwrap().is_some());
    }

    #[test]
    fn body_summary_receipt_projects_for_non_english_locale_and_rejects_tamper() {
        use body_summary::{Copy, KnownMetric, MetricLabel};

        let root = tempfile::tempdir().unwrap();
        let summary_path = root.path().join("imports/20261123_120000/summary.md");
        std::fs::create_dir_all(summary_path.parent().unwrap()).unwrap();
        let mut doc = Document::default();
        doc.push_body_summary(Copy::Heading {
            source: "Apple Health".into(),
        });
        doc.push_str("\n\n");
        doc.push_body_summary(Copy::CountsBase {
            written: 1,
            unchanged: 0,
            unreadable: 0,
        });
        doc.push_str(" ");
        doc.push_body_summary(Copy::PlacedZone {
            zone: "America/Denver".into(),
        });
        doc.push_str("\n\n");
        doc.push_body_summary(Copy::SectionRead);
        doc.push_str("\n\n");
        doc.push_body_summary(Copy::MetricCountBullet {
            metric: MetricLabel::Known {
                metric: KnownMetric::Heartrate,
            },
            count: 5,
        });
        doc.push_str("\n\n");
        std::fs::write(&summary_path, doc.as_bytes()).unwrap();
        doc.save_display_receipt_private(&summary_path).unwrap();

        assert!(
            summary_path
                .parent()
                .unwrap()
                .join("summary.md.display")
                .is_file()
        );
        assert!(index_stamp(root.path(), &summary_path, &doc).is_some());

        let locale = solstone_core_window_catalog::packaged_locale(Some("en-XA"));
        if locale != ENGLISH {
            let projected = project_talent_output(root.path(), &summary_path, &doc, locale)
                .expect("verified body summary projects");
            assert_ne!(projected, &*doc);
            assert!(projected.contains("America/Denver"));
            assert!(projected.contains("5"));
            std::fs::write(&summary_path, format!("{}\ntampered", &*doc)).unwrap();
            assert!(
                project_talent_output(
                    root.path(),
                    &summary_path,
                    &format!("{}\ntampered", &*doc),
                    locale
                )
                .is_none()
            );
        }
    }

    #[test]
    fn several_days_in_a_stored_summary_are_listed_the_readers_way() {
        use body_summary::{Copy, KnownMetric, MetricLabel};

        // A line and its receipt, as an import saved them.
        const LINE: &str = "- heart rate: 2 not added; the journal can't tell whether they were in what you deleted from DAYS";
        const RECEIPT: &str = r#"{"version":1,"source_sha256":"SHA","spans":[{"start":0,"end":END,"copy":{"message":"body_summary","copy":{"kind":"unsure_bullet","endpoint":{"metric_kind":"known","metric":"heartrate"},"count":2,"days":{"start":FROM,"end":END}}}}]}"#;

        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("imports/20261123_120000/summary.md");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let read = |days: &str| {
            let line = LINE.replace("DAYS", days);
            let receipt = RECEIPT
                .replace("SHA", &format!("{:x}", Sha256::digest(&line)))
                .replace("END", &line.len().to_string())
                .replace("FROM", &(line.len() - days.len()).to_string());
            let mut doc = Document::default();
            doc.push_body_summary(Copy::UnsureBullet {
                endpoint: MetricLabel::Known {
                    metric: KnownMetric::Heartrate,
                },
                count: 2,
                days: days.into(),
            });
            assert_eq!(&*doc, line, "English stays as it was saved");
            doc.save_display_receipt_private(&path).unwrap();
            let saved = std::fs::read_to_string(display_receipt_path(&path)).unwrap();
            assert_eq!(saved.trim(), receipt);
            std::fs::write(&path, &line).unwrap();
            project_talent_output(root.path(), &path, &line, "de").unwrap()
        };
        let days = ["2026-03-01", "2026-03-02", "2026-03-04"];
        for (stored, days) in [
            ("2026-03-01, 2026-03-02 and 2026-03-04", &days[..]),
            ("2026-03-01 and 2026-03-02", &days[..2]),
        ] {
            let german = read(stored);
            assert!(!german.contains(" and "), "{german}");
            let listed = solstone_core_window_catalog::list_and("de", days);
            assert!(german.contains(&listed), "{german}");
        }
        assert!(read("2026-03-01").contains("2026-03-01"));
    }

    #[test]
    fn a_stored_event_time_is_on_the_readers_clock() {
        // An event and its receipt, as an import saved them.
        const EVENT: &str = "**2026-10-27 09:00 AM – 01:15 PM** (255 min)";
        const RECEIPT: &str = r#"{"version":1,"source_sha256":"SHA","spans":[{"start":0,"end":END,"copy":{"message":"imported","copy":{"kind":"event_timed_duration","when":{"start":2,"end":34},"minutes":255}}}]}"#;

        let root = tempfile::tempdir().unwrap();
        let path = root
            .path()
            .join("chronicle/20261027/import.ics/090000_300/event_transcript.md");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut doc = Document::default();
        doc.push_imported(imported::Copy::EventTimedDuration {
            when: "2026-10-27 09:00 AM – 01:15 PM".into(),
            minutes: 255,
        });
        assert_eq!(&*doc, EVENT);
        std::fs::write(&path, EVENT).unwrap();
        doc.save_display_receipt_private(&path).unwrap();
        let saved = std::fs::read_to_string(display_receipt_path(&path)).unwrap();
        let sha = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(EVENT));
        assert_eq!(
            saved.trim(),
            RECEIPT
                .replace("SHA", &sha)
                .replace("END", &EVENT.len().to_string())
        );
        let german = project_file(root.path(), &path, EVENT, "de", None).unwrap();
        assert!(german.contains("2026-10-27 9:00 – 13:15"), "{german}");
        assert_eq!(
            project_file(root.path(), &path, EVENT, ENGLISH, None).unwrap_or(EVENT.into()),
            EVENT
        );
    }

    #[test]
    fn stored_oura_scopes_are_listed_the_readers_way() {
        use body_summary::{Copy, KnownMetric, MetricLabel, OuraRefusalCopy};

        // Three scopes, as they were saved: one English phrase.
        const SCOPES: &str = r#""daily" and "spo2" and "tag""#;
        let refusal = |scopes: &str, locale: &str| {
            Copy::OuraRefusedLine {
                endpoint: MetricLabel::Known {
                    metric: KnownMetric::Tags,
                },
                why: OuraRefusalCopy::Named {
                    scopes: scopes.into(),
                },
            }
            .render(locale)
        };
        assert!(refusal(SCOPES, ENGLISH).contains(SCOPES));
        let german = refusal(SCOPES, "de");
        assert!(!german.contains(" and "), "{german}");
        for part in [r#""daily""#, r#""spo2""#, r#""tag""#, "und"] {
            assert!(german.contains(part), "{german}");
        }
        assert!(refusal(r#""daily""#, "de").contains(r#""daily""#));
        // Words Oura wrote itself are not a list of ours.
        assert!(refusal("this and that", "de").contains("this and that"));

        // A line and receipt saved before the list was put in other languages.
        const LINE: &str = r#"tags: Oura says this needs the "daily" and "spo2" and "tag" permission; to bring it in, connect Oura again and allow it"#;
        const RECEIPT: &str = r#"{"version":1,"source_sha256":"SHA","spans":[{"start":0,"end":END,"copy":{"message":"body_summary","copy":{"kind":"oura_refused_line","endpoint":{"metric_kind":"known","metric":"tags"},"why":{"refusal_kind":"named","scopes":{"start":FROM,"end":TO}}}}}]}"#;
        let line = refusal(SCOPES, ENGLISH);
        assert!(line.ends_with(LINE.split_once(": ").unwrap().1), "{line}");
        let from = line.find(SCOPES).unwrap();
        let receipt = RECEIPT
            .replace(
                "SHA",
                &format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(&line)),
            )
            .replace("END", &line.len().to_string())
            .replace("FROM", &from.to_string())
            .replace("TO", &(from + SCOPES.len()).to_string());
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("imports/20261123_120000/summary.md");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &line).unwrap();
        std::fs::write(display_receipt_path(&path), receipt).unwrap();
        let shown = project_talent_output(root.path(), &path, &line, "de").unwrap();
        assert_eq!(shown, german);
    }

    #[test]
    fn screen_text_saved_before_its_notice_was_reworded_still_follows_the_reader() {
        for (notice, earlier) in [
            (
                Message::ScreenOcrNotice,
                "text recognized from your screens. it may contain recognition errors. this says what was visible, not what you read, typed or did. masking passwords and other secrets is best effort; your redaction rules do not apply.",
            ),
            (
                Message::TerminalNotice,
                "text shown in your terminal. this says what was visible, not what you read, typed or did. masking passwords and other secrets is best effort; your redaction rules do not apply.",
            ),
        ] {
            let source = format!("{earlier}\n\n- first line\n");
            let receipt = |source: &str, end: usize| Receipt {
                version: 1,
                source_sha256: format!("{:x}", Sha256::digest(source.as_bytes())),
                spans: vec![Span {
                    start: 0,
                    end,
                    copy: notice.clone(),
                }],
            };
            assert_eq!(
                receipt(&source, earlier.len()).render(&source, "de", None),
                Some(format!("{}\n\n- first line\n", notice.render("de")))
            );
            // Any other text under the same receipt is refused.
            let other = source
                .replacen("terminal", "window", 1)
                .replacen("screens", "windows", 1);
            let end = other.find('\n').unwrap();
            assert_eq!(receipt(&other, end).render(&other, "de", None), None);
        }
    }

    #[test]
    fn kept_facets_are_in_the_readers_language_and_older_summaries_keep_their_phrase() {
        use body_summary::{Copy, FacetsSpec, KeptFacets};

        // A summary and receipt as they were saved when the phrase was stored.
        const OLDER: &str = "2 updated entries stayed under your work facet, where they were already filed.\n\n3 workouts stayed under your work facet, where they were already filed.\n\n";
        const OLDER_RECEIPT: &str = r#"{"version":1,"source_sha256":"6826b09ea8930f575cabdefbb37f53f8c756f82082d1bb1ac5b372fd0695c975","spans":[{"start":0,"end":78,"copy":{"message":"body_summary","copy":{"kind":"retained_revisions","count":2,"facets":{"start":31,"end":46}}}},{"start":80,"end":151,"copy":{"message":"body_summary","copy":{"kind":"strava_kept_filed","count":3,"facet":{"start":24,"end":39}}}}]}"#;
        const PHRASE: &str = "your work facet";

        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("imports/20261123_120000/summary.md");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, OLDER).unwrap();
        std::fs::write(display_receipt_path(&path), OLDER_RECEIPT).unwrap();
        let older = project_talent_output(root.path(), &path, OLDER, "de").unwrap();
        assert_ne!(older, OLDER);
        assert_eq!(older.matches(PHRASE).count(), 2);

        let named = FacetsSpec::One {
            facet: "work".into(),
        };
        let mut doc = Document::default();
        doc.push_body_summary(Copy::RetainedRevisions {
            count: 2,
            facets: KeptFacets::Named(named.clone()),
        });
        doc.push_str("\n\n");
        doc.push_body_summary(Copy::StravaKeptFiled {
            count: 3,
            facet: KeptFacets::Named(named.clone()),
        });
        doc.push_str("\n\n");
        assert_eq!(&*doc, OLDER);
        std::fs::write(&path, doc.as_bytes()).unwrap();
        doc.save_display_receipt_private(&path).unwrap();
        let german = project_talent_output(root.path(), &path, &doc, "de").unwrap();
        assert_eq!(german.matches(PHRASE).count(), 0);
        assert_eq!(german.matches(&named.render("de")).count(), 2);
    }

    #[test]
    fn body_day_value_tally_receipt_projects_and_deserializes_legacy_v1_tallies() {
        use body_day::{Copy, TallyKind};

        let root = tempfile::tempdir().unwrap();
        let body_path = root.path().join("chronicle/20261010/body.md");
        std::fs::create_dir_all(body_path.parent().unwrap()).unwrap();
        let mut doc = Document::default();
        doc.push_str("- ");
        doc.push_message(Message::BodyDay {
            copy: Copy::Tally {
                section: TallyKind::Reading,
                count: 2,
                name: "heart rate".into(),
                value: Some("71–88 bpm".into()),
                start: Some("00:00".into()),
                end: Some("23:30".into()),
                recorder: Some("Synthetic Watch".into()),
                entered: false,
            },
        });
        doc.push_str("\n");
        assert_eq!(
            &*doc,
            "- heart rate: 71–88 bpm, 2 readings, 00:00 to 23:30 (Synthetic Watch)\n"
        );
        std::fs::write(&body_path, doc.as_bytes()).unwrap();
        doc.save_display_receipt(&body_path).unwrap();

        let locale = solstone_core_window_catalog::packaged_locale(Some("en-XA"));
        if locale != ENGLISH {
            let projected = project_file(root.path(), &body_path, doc.trim(), locale, None)
                .expect("verified body day value tally projects");
            assert!(projected.contains("71–88 bpm"), "{projected}");
            assert!(projected.contains("Synthetic Watch"), "{projected}");
        }

        // Legacy v1 receipt without `value` key still deserializes cleanly.
        let legacy: Copy = serde_json::from_value(serde_json::json!({
            "kind": "tally",
            "section": "reading",
            "count": 1,
            "name": "heart rate",
            "start": "06:31",
            "end": null,
            "recorder": null,
            "entered": false,
        }))
        .unwrap();
        assert_eq!(legacy.render(ENGLISH), "heart rate: 1 reading, 06:31");

        // Logged tally with a value is rejected by map_text.
        let invalid_logged: Message = Message::BodyDay {
            copy: Copy::Tally {
                section: TallyKind::Logged,
                count: 1,
                name: "caffeine".into(),
                value: Some("100 mg".into()),
                start: Some("09:00".into()),
                end: None,
                recorder: None,
                entered: true,
            },
        };
        assert!(invalid_logged.map_text(|s| Some(s.clone())).is_none());
    }

    #[test]
    fn stored_list_receipts_keep_items_apart_for_every_site_and_preserve_commas() {
        use body_day::Copy as BodyDayCopy;
        use body_summary::{Copy as SummaryCopy, FacetsSpec, KeptFacets};
        use imported::Copy as ImportedCopy;

        let root = tempfile::tempdir().unwrap();
        let titles = vec![
            "Home".to_owned(),
            "Work, personal".to_owned(),
            "Zebra".to_owned(),
        ];
        let with_earlier = vec![
            "(earlier)".to_owned(),
            "Home".to_owned(),
            "Work, personal".to_owned(),
            "Zebra".to_owned(),
        ];

        // 1 & 2. FacetsSpec::Many (inside KeptFacets::Named) and FacetsSpec::WithEarlierMany
        let summary_path = root.path().join("imports/20261228_120000/summary.md");
        std::fs::create_dir_all(summary_path.parent().unwrap()).unwrap();
        let mut summary = Document::default();
        summary.push_body_summary(SummaryCopy::RetainedRevisions {
            count: 2,
            facets: KeptFacets::Named(FacetsSpec::from_titles(&titles, "(earlier)")),
        });
        summary.push_str("\n\n");
        summary.push_body_summary(SummaryCopy::ListedMoved {
            count: 3,
            facets: FacetsSpec::from_titles(&with_earlier, "(earlier)"),
        });
        summary.push_str("\n\n");
        assert_eq!(
            &*summary,
            "2 updated entries stayed under your Home, Work, personal and Zebra facets, where they were already filed.\n\n\
             3 records already listed on the activities view moved to this import's facet, from your Home, Work, personal and Zebra facets and an earlier filing.\n\n"
        );
        std::fs::write(&summary_path, summary.as_bytes()).unwrap();
        summary.save_display_receipt_private(&summary_path).unwrap();
        let summary_rel = "imports/20261228_120000/summary.md";
        let summary_stamp = index_stamp(root.path(), &summary_path, &summary).unwrap();
        let summary_chunks = crate::chunker::format_markdown(&summary).chunks;

        // 3, 4 & 5. body_day::{Experience, Documents, Words(owner=false/true)}
        let body_rel = "20261228/body.md";
        let body_path = root.path().join("chronicle").join(body_rel);
        std::fs::create_dir_all(body_path.parent().unwrap()).unwrap();
        let body_receipt_path = day_projection_receipt(root.path(), &body_path).unwrap();
        std::fs::create_dir_all(body_receipt_path.parent().unwrap()).unwrap();
        let mut body = Document::default();
        body.push_str("- ");
        body.push_message(Message::BodyDay {
            copy: BodyDayCopy::Experience {
                continuing: false,
                experience: Some("workout".into()),
                name: "running".into(),
                start: "07:00".into(),
                end: "07:50".into(),
                recorder: Some("Oura".into()),
                words: TextList::from_items(vec![
                    "Home".into(),
                    "Work, personal".into(),
                    "Zebra".into(),
                ]),
            },
        });
        body.push_str("\n- ");
        body.push_message(Message::BodyDay {
            copy: BodyDayCopy::Documents {
                count: 3,
                source: "Oura".into(),
                leading: TextList::from_items(vec!["Home".into(), "Work, personal".into()]),
                last: "Zebra".into(),
            },
        });
        body.push_str("\n- ");
        body.push_message(Message::BodyDay {
            copy: BodyDayCopy::Words {
                owner: false,
                words: TextList::from_items(vec![
                    "Home".into(),
                    "Work, personal".into(),
                    "Zebra".into(),
                ])
                .unwrap(),
            },
        });
        body.push_str("\n- ");
        body.push_message(Message::BodyDay {
            copy: BodyDayCopy::Words {
                owner: true,
                words: TextList::from_items(vec![
                    "Home".into(),
                    "Work, personal".into(),
                    "Zebra".into(),
                ])
                .unwrap(),
            },
        });
        body.push_str("\n");
        assert_eq!(
            &*body,
            "- workout: running, 07:00 to 07:50 (Oura): Home, Work, personal, Zebra\n\
             - Oura's daily documents for this date: Home, Work, personal and Zebra\n\
             - in the source's words: Home, Work, personal, Zebra\n\
             - in the owner's words: Home, Work, personal, Zebra\n"
        );
        std::fs::write(&body_path, body.as_bytes()).unwrap();
        std::fs::write(
            &body_receipt_path,
            body.display_receipt_bytes().unwrap().unwrap(),
        )
        .unwrap();
        let body_stamp = index_stamp(root.path(), &body_path, &body).unwrap();
        let body_chunks = crate::chunker::format_markdown(&body).chunks;

        // 6. imported::EventWith (standalone line so IndexedDisplay::load also exercises it)
        let event_rel = "20261228/import.ics/100000_60/event_transcript.md";
        let event_path = root.path().join("chronicle").join(event_rel);
        std::fs::create_dir_all(event_path.parent().unwrap()).unwrap();
        let mut event = Document::default();
        event.push_imported(ImportedCopy::EventWith {
            names: TextList::from_items(vec!["Alice".into(), "Doe, Jane".into(), "Bob".into()])
                .unwrap(),
        });
        event.push_str("\n");
        assert_eq!(&*event, "With: Alice, Doe, Jane, Bob\n");
        std::fs::write(&event_path, event.as_bytes()).unwrap();
        event.save_display_receipt_private(&event_path).unwrap();
        let event_stamp = index_stamp(root.path(), &event_path, &event).unwrap();
        let event_chunks = crate::chunker::format_markdown(&event).chunks;

        // 7. imported::EvernoteTags
        let note_rel = "20261228/import.evernote/110000_60/note_transcript.md";
        let note_path = root.path().join("chronicle").join(note_rel);
        std::fs::create_dir_all(note_path.parent().unwrap()).unwrap();
        let mut note = Document::default();
        note.push_imported(ImportedCopy::EvernoteTags {
            tags: TextList::from_items(vec![
                "Home".into(),
                "Work, personal".into(),
                "Zebra".into(),
            ])
            .unwrap(),
        });
        note.push_str("\n");
        assert_eq!(&*note, "tags: Home, Work, personal, Zebra\n");
        std::fs::write(&note_path, note.as_bytes()).unwrap();
        note.save_display_receipt_private(&note_path).unwrap();
        let note_stamp = index_stamp(root.path(), &note_path, &note).unwrap();
        let note_chunks = crate::chunker::format_markdown(&note).chunks;

        for (locale, sep) in [("ja", "、"), ("zh-Hans", "、"), ("my", "၊ "), ("th", " ")] {
            let expected_two = format!("Home{sep}Work, personal");
            let expected_three = format!("Home{sep}Work, personal{sep}Zebra");
            let expected_people = format!("Alice{sep}Doe, Jane{sep}Bob");

            // summary.md via project_talent_output and IndexedDisplay::load
            let projected_summary =
                project_talent_output(root.path(), &summary_path, &summary, locale)
                    .unwrap_or_else(|| panic!("summary projected in {locale}"));
            assert_eq!(
                projected_summary.matches(&expected_two).count(),
                2,
                "{locale}: {projected_summary}"
            );
            assert!(
                !projected_summary.contains("Home, Work"),
                "{locale}: {projected_summary}"
            );
            let indexed_summary = IndexedDisplay::load(
                root.path(),
                summary_rel,
                &summary_stamp,
                locale,
                DisplayUse::Record,
            )
            .unwrap_or_else(|| panic!("summary indexed in {locale}"));
            let indexed_summary_text: String = summary_chunks
                .iter()
                .enumerate()
                .map(|(i, chunk)| {
                    indexed_summary
                        .get(i as i64, &chunk.markdown)
                        .unwrap_or_else(|| panic!("summary chunk {i} in {locale}"))
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(
                indexed_summary_text.matches(&expected_two).count(),
                2,
                "{locale}: {indexed_summary_text}"
            );

            // body.md via project_file and IndexedDisplay::load
            let projected_body = project_file(root.path(), &body_path, body.trim(), locale, None)
                .unwrap_or_else(|| panic!("body projected in {locale}"));
            assert_eq!(
                projected_body.matches(&expected_three).count(),
                3,
                "{locale}: {projected_body}"
            );
            assert_eq!(
                projected_body.matches(&expected_two).count(),
                4,
                "{locale}: {projected_body}"
            );
            assert!(
                !projected_body.contains("Home, Work")
                    && !projected_body.contains("personal, Zebra"),
                "{locale}: {projected_body}"
            );
            let indexed_body = IndexedDisplay::load(
                root.path(),
                body_rel,
                &body_stamp,
                locale,
                DisplayUse::Record,
            )
            .unwrap_or_else(|| panic!("body indexed in {locale}"));
            let indexed_body_text: String = body_chunks
                .iter()
                .enumerate()
                .map(|(i, chunk)| {
                    indexed_body
                        .get(i as i64, &chunk.markdown)
                        .unwrap_or_else(|| panic!("body chunk {i} in {locale}"))
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(
                indexed_body_text.matches(&expected_three).count(),
                3,
                "{locale}: {indexed_body_text}"
            );

            // event_transcript.md via project_file and IndexedDisplay::load
            let projected_event =
                project_file(root.path(), &event_path, event.trim(), locale, None)
                    .unwrap_or_else(|| panic!("event projected in {locale}"));
            assert!(
                projected_event.contains(&expected_people),
                "{locale}: {projected_event}"
            );
            assert!(
                !projected_event.contains("Alice, Doe") && !projected_event.contains("Jane, Bob"),
                "{locale}: {projected_event}"
            );
            let indexed_event = IndexedDisplay::load(
                root.path(),
                event_rel,
                &event_stamp,
                locale,
                DisplayUse::Record,
            )
            .unwrap_or_else(|| panic!("event indexed in {locale}"));
            let shown_event = indexed_event
                .get(0, &event_chunks[0].markdown)
                .unwrap_or_else(|| panic!("event chunk 0 in {locale}"));
            assert!(
                shown_event.contains(&expected_people),
                "{locale}: {shown_event}"
            );

            // note_transcript.md via project_file and IndexedDisplay::load
            let projected_note = project_file(root.path(), &note_path, note.trim(), locale, None)
                .unwrap_or_else(|| panic!("note projected in {locale}"));
            assert!(
                projected_note.contains(&expected_three),
                "{locale}: {projected_note}"
            );
            assert!(
                !projected_note.contains("Home, Work")
                    && !projected_note.contains("personal, Zebra"),
                "{locale}: {projected_note}"
            );
            let indexed_note = IndexedDisplay::load(
                root.path(),
                note_rel,
                &note_stamp,
                locale,
                DisplayUse::Record,
            )
            .unwrap_or_else(|| panic!("note indexed in {locale}"));
            let shown_note = indexed_note
                .get(0, &note_chunks[0].markdown)
                .unwrap_or_else(|| panic!("note chunk 0 in {locale}"));
            assert!(
                shown_note.contains(&expected_three),
                "{locale}: {shown_note}"
            );
        }
    }

    #[test]
    fn stored_list_receipts_bind_well_past_32_items_scale_and_keep_pua_owner_text() {
        use body_day::Copy as BodyDayCopy;
        use body_summary::{Copy as SummaryCopy, FacetsSpec};
        use imported::Copy as ImportedCopy;
        use location_day::{Area, Copy as LocationCopy, Landmarks, Location, Moment};

        let root = tempfile::tempdir().unwrap();
        let fifty: Vec<String> = (1..=50).map(|n| format!("item-{n:02}")).collect();
        let mut docs_leading = fifty.clone();
        let docs_last = docs_leading.pop().unwrap();

        let cases: Vec<(&str, Document, Vec<String>)> = vec![
            (
                "chronicle/20261228/import.ics/100000_60/event_transcript.md",
                {
                    let mut doc = Document::default();
                    doc.push_imported(ImportedCopy::EventWith {
                        names: TextList::from_items(fifty.clone()).unwrap(),
                    });
                    doc.push_str("\n");
                    doc
                },
                fifty.clone(),
            ),
            (
                "chronicle/20261228/import.evernote/100000_60/note_transcript.md",
                {
                    let mut doc = Document::default();
                    doc.push_imported(ImportedCopy::EvernoteTags {
                        tags: TextList::from_items(fifty.clone()).unwrap(),
                    });
                    doc.push_str("\n");
                    doc
                },
                fifty.clone(),
            ),
            (
                "imports/20261228_130000/summary.md",
                {
                    let mut doc = Document::default();
                    doc.push_body_summary(SummaryCopy::ListedMoved {
                        count: 50,
                        facets: FacetsSpec::from_titles(&fifty, "(earlier)"),
                    });
                    doc.push_str("\n");
                    doc
                },
                docs_leading.clone(),
            ),
            (
                "chronicle/20261228/body.md",
                {
                    let mut doc = Document::default();
                    doc.push_str("- ");
                    doc.push_message(Message::BodyDay {
                        copy: BodyDayCopy::Words {
                            owner: true,
                            words: TextList::from_items(fifty.clone()).unwrap(),
                        },
                    });
                    doc.push_str("\n- ");
                    doc.push_message(Message::BodyDay {
                        copy: BodyDayCopy::Documents {
                            count: 50,
                            source: "Oura".into(),
                            leading: TextList::from_items(docs_leading.clone()),
                            last: docs_last.clone(),
                        },
                    });
                    doc.push_str("\n");
                    doc
                },
                fifty.clone(),
            ),
            (
                "chronicle/20261228/location.md",
                {
                    let mut doc = Document::default();
                    doc.push_str("- ");
                    doc.push_message(Message::LocationDay {
                        copy: Box::new(LocationCopy::CheckIn {
                            location: Location {
                                area: Area::Inside("Golden".into()),
                                landmarks: Some(Landmarks {
                                    at: None,
                                    near: fifty.clone(),
                                }),
                                owner_name: None,
                                place_key: None,
                            },
                            time: Moment {
                                month_day: None,
                                clock: "10:00".into(),
                            },
                        }),
                    });
                    doc.push_str("\n");
                    doc
                },
                docs_leading.clone(),
            ),
        ];

        for (rel, doc, expected_items) in cases {
            let path = root.path().join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let receipt_bytes = doc
                .display_receipt_bytes()
                .unwrap_or_else(|err| panic!("50-item receipt for {rel}: {err}"))
                .expect("non-empty receipt");
            let receipt_path = talent_receipt_path(root.path(), &path).unwrap();
            std::fs::create_dir_all(receipt_path.parent().unwrap()).unwrap();
            std::fs::write(&path, doc.as_bytes()).unwrap();
            std::fs::write(&receipt_path, &receipt_bytes).unwrap();
            for (locale, sep) in [("ja", "、"), ("zh-Hans", "、"), ("my", "၊ "), ("th", " ")] {
                let projected = project_file(root.path(), &path, doc.trim(), locale, None)
                    .unwrap_or_else(|| panic!("50-item projection for {rel} in {locale}"));
                let joined = expected_items.join(sep);
                assert!(
                    projected.contains(&joined),
                    "{rel} in {locale}: expected {joined:?} in {projected}"
                );
            }
        }

        // 1,000-attendee EventWith stays well under MAX_RECEIPT and projects linearly in ja.
        let thousand: Vec<String> = (1..=1_000).map(|n| format!("guest-{n:04}")).collect();
        let big_path = root
            .path()
            .join("chronicle/20261229/import.ics/100000_60/event_transcript.md");
        std::fs::create_dir_all(big_path.parent().unwrap()).unwrap();
        let mut big = Document::default();
        big.push_imported(ImportedCopy::EventWith {
            names: TextList::from_items(thousand.clone()).unwrap(),
        });
        big.push_str("\n");
        let big_receipt = big
            .display_receipt_bytes()
            .expect("1,000-item binding succeeds")
            .expect("receipt bytes");
        assert!(big_receipt.len() < MAX_RECEIPT, "{}", big_receipt.len());
        std::fs::write(&big_path, big.as_bytes()).unwrap();
        big.save_display_receipt_private(&big_path).unwrap();
        let big_ja = project_file(root.path(), &big_path, big.trim(), "ja", None)
            .expect("1,000-item event projects in ja");
        assert!(big_ja.contains(&thousand.join("、")));

        // Owner strings containing Supplementary PUA-A characters bind and project cleanly.
        let pua_items = vec!["\u{f0000} first".to_owned(), "\u{f0001} second".to_owned()];
        for (rel, copy) in [
            (
                "chronicle/20261230/import.ics/100000_60/event_transcript.md",
                ImportedCopy::EventWith {
                    names: TextList::from_items(pua_items.clone()).unwrap(),
                },
            ),
            (
                "chronicle/20261230/import.evernote/100000_60/note_transcript.md",
                ImportedCopy::EvernoteTags {
                    tags: TextList::from_items(pua_items.clone()).unwrap(),
                },
            ),
        ] {
            let path = root.path().join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let mut doc = Document::default();
            doc.push_imported(copy);
            doc.push_str("\n");
            std::fs::write(&path, doc.as_bytes()).unwrap();
            doc.save_display_receipt_private(&path).unwrap();
            let ja = project_file(root.path(), &path, doc.trim(), "ja", None)
                .unwrap_or_else(|| panic!("PUA-A projection for {rel}"));
            assert!(
                ja.contains("\u{f0000} first、\u{f0001} second"),
                "{rel}: {ja}"
            );
        }
    }

    #[test]
    fn legacy_v1_joined_list_receipts_project_without_splitting_owner_commas() {
        let root = tempfile::tempdir().unwrap();
        let sha = |text: &str| format!("{:x}", Sha256::digest(text.as_bytes()));

        // Independent legacy v1 JSON receipts: every list field is a single {"start","end"}
        // range object, matching receipts saved before items were kept apart.
        let summary_src = "2 updated entries stayed under your Home, Work, personal and Zebra facets, where they were already filed.\n\n\
             3 records already listed on the activities view moved to this import's facet, from your Home, Work, personal and Zebra facets and an earlier filing.\n\n";
        let summary_span1_end = summary_src.find("\n\n").unwrap();
        let summary_span2_start = summary_span1_end + 2;
        let summary_span2_end = summary_src.len() - 2;
        let summary_line1 = &summary_src[..summary_span1_end];
        let summary_line2 = &summary_src[summary_span2_start..summary_span2_end];
        let r1_start = summary_line1.find("Home, Work, personal").unwrap();
        let r1_end = r1_start + "Home, Work, personal".len();
        let l1_start = summary_line1.find("Zebra").unwrap();
        let l1_end = l1_start + "Zebra".len();
        let r2_start = summary_line2.find("Home, Work, personal").unwrap();
        let r2_end = r2_start + "Home, Work, personal".len();
        let l2_start = summary_line2.find("Zebra").unwrap();
        let l2_end = l2_start + "Zebra".len();
        let legacy_summary_receipt = format!(
            r#"{{"version":1,"source_sha256":"{}","spans":[{{"start":0,"end":{summary_span1_end},"copy":{{"message":"body_summary","copy":{{"kind":"retained_revisions","count":2,"facets":{{"facets_kind":"many","rest":{{"start":{r1_start},"end":{r1_end}}},"last":{{"start":{l1_start},"end":{l1_end}}}}}}}}}}},{{"start":{summary_span2_start},"end":{summary_span2_end},"copy":{{"message":"body_summary","copy":{{"kind":"listed_moved","count":3,"facets":{{"facets_kind":"with_earlier_many","rest":{{"start":{r2_start},"end":{r2_end}}},"last":{{"start":{l2_start},"end":{l2_end}}}}}}}}}}}]}}"#,
            sha(summary_src)
        );
        let summary_path = root.path().join("imports/20261101_120000/summary.md");
        std::fs::create_dir_all(summary_path.parent().unwrap()).unwrap();
        std::fs::write(&summary_path, summary_src).unwrap();
        std::fs::write(display_receipt_path(&summary_path), legacy_summary_receipt).unwrap();
        let summary_ja =
            project_talent_output(root.path(), &summary_path, summary_src, "ja").unwrap();
        assert_ne!(summary_ja, summary_src);
        assert_eq!(
            summary_ja.matches("Home, Work, personal").count(),
            2,
            "{summary_ja}"
        );

        let body_src = "- workout: running, 07:00 to 07:50 (Oura): Home, Work, personal, Zebra\n\
             - Oura's daily documents for this date: Home, Work, personal and Zebra\n\
             - in the owner's words: Home, Work, personal, Zebra\n";
        let lines: Vec<&str> = body_src.lines().collect();
        let b1_start = 2usize;
        let b1_end = lines[0].len();
        let b2_start = lines[0].len() + 1 + 2;
        let b2_end = lines[0].len() + 1 + lines[1].len();
        let b3_start = lines[0].len() + 1 + lines[1].len() + 1 + 2;
        let b3_end = body_src.len() - 1;
        let e_body = &body_src[b1_start..b1_end];
        let d_body = &body_src[b2_start..b2_end];
        let w_body = &body_src[b3_start..b3_end];
        let span_of = |hay: &str, needle: &str| {
            let s = hay.find(needle).unwrap();
            (s, s + needle.len())
        };
        let (ek_s, ek_e) = span_of(e_body, "workout");
        let (en_s, en_e) = span_of(e_body, "running");
        let (es_s, es_e) = span_of(e_body, "07:00");
        let (ee_s, ee_e) = span_of(e_body, "07:50");
        let (er_s, er_e) = span_of(e_body, "Oura");
        let (ew_s, ew_e) = span_of(e_body, "Home, Work, personal, Zebra");
        let (ds_s, ds_e) = span_of(d_body, "Oura");
        let (dl_s, dl_e) = span_of(d_body, "Home, Work, personal");
        let (dz_s, dz_e) = span_of(d_body, "Zebra");
        let (ww_s, ww_e) = span_of(w_body, "Home, Work, personal, Zebra");
        let legacy_body_receipt = format!(
            r#"{{"version":1,"source_sha256":"{}","spans":[{{"start":{b1_start},"end":{b1_end},"copy":{{"message":"body_day","copy":{{"kind":"experience","continuing":false,"experience":{{"start":{ek_s},"end":{ek_e}}},"name":{{"start":{en_s},"end":{en_e}}},"start":{{"start":{es_s},"end":{es_e}}},"end":{{"start":{ee_s},"end":{ee_e}}},"recorder":{{"start":{er_s},"end":{er_e}}},"words":{{"start":{ew_s},"end":{ew_e}}}}}}}}},{{"start":{b2_start},"end":{b2_end},"copy":{{"message":"body_day","copy":{{"kind":"documents","count":3,"source":{{"start":{ds_s},"end":{ds_e}}},"leading":{{"start":{dl_s},"end":{dl_e}}},"last":{{"start":{dz_s},"end":{dz_e}}}}}}}}},{{"start":{b3_start},"end":{b3_end},"copy":{{"message":"body_day","copy":{{"kind":"words","owner":true,"words":{{"start":{ww_s},"end":{ww_e}}}}}}}}}]}}"#,
            sha(body_src)
        );
        let body_path = root.path().join("chronicle/20261101/body.md");
        let body_receipt_path = day_projection_receipt(root.path(), &body_path).unwrap();
        std::fs::create_dir_all(body_receipt_path.parent().unwrap()).unwrap();
        std::fs::write(&body_path, body_src).unwrap();
        std::fs::write(&body_receipt_path, legacy_body_receipt).unwrap();
        let body_ja = project_file(root.path(), &body_path, body_src.trim(), "ja", None).unwrap();
        assert_ne!(body_ja, body_src.trim());
        assert_eq!(
            body_ja.matches("Home, Work, personal, Zebra").count(),
            2,
            "{body_ja}"
        );
        assert_eq!(
            body_ja.matches("Home, Work, personal").count(),
            3,
            "{body_ja}"
        );

        let event_src = "With: Alice, Doe, Jane, Bob\n";
        let legacy_event_receipt = format!(
            r#"{{"version":1,"source_sha256":"{}","spans":[{{"start":0,"end":27,"copy":{{"message":"imported","copy":{{"kind":"event_with","names":{{"start":6,"end":27}}}}}}}}]}}"#,
            sha(event_src)
        );
        let event_path = root
            .path()
            .join("chronicle/20261101/import.ics/100000_60/event_transcript.md");
        let event_receipt_path = display_receipt_path(&event_path);
        std::fs::create_dir_all(event_receipt_path.parent().unwrap()).unwrap();
        std::fs::write(&event_path, event_src).unwrap();
        std::fs::write(&event_receipt_path, legacy_event_receipt).unwrap();
        let event_ja =
            project_file(root.path(), &event_path, event_src.trim(), "ja", None).unwrap();
        assert_ne!(event_ja, event_src.trim());
        assert!(event_ja.contains("Alice, Doe, Jane, Bob"), "{event_ja}");

        let note_src = "tags: Home, Work, personal, Travel\n";
        let legacy_note_receipt = format!(
            r#"{{"version":1,"source_sha256":"{}","spans":[{{"start":0,"end":34,"copy":{{"message":"imported","copy":{{"kind":"evernote_tags","tags":{{"start":6,"end":34}}}}}}}}]}}"#,
            sha(note_src)
        );
        let note_path = root
            .path()
            .join("chronicle/20261101/import.evernote/100000_60/note_transcript.md");
        let note_receipt_path = display_receipt_path(&note_path);
        std::fs::create_dir_all(note_receipt_path.parent().unwrap()).unwrap();
        std::fs::write(&note_path, note_src).unwrap();
        std::fs::write(&note_receipt_path, legacy_note_receipt).unwrap();
        let note_ja = project_file(root.path(), &note_path, note_src.trim(), "ja", None).unwrap();
        assert_ne!(note_ja, note_src.trim());
        assert!(
            note_ja.contains("Home, Work, personal, Travel"),
            "{note_ja}"
        );
    }

    #[test]
    fn single_item_text_lists_keep_legacy_v1_object_wire_shape() {
        use body_day::Copy as BodyDayCopy;
        use body_summary::{Copy as SummaryCopy, FacetsSpec};
        use imported::Copy as ImportedCopy;

        let parse_span_copy = |doc: &Document| -> serde_json::Value {
            let bytes = doc.display_receipt_bytes().unwrap().unwrap();
            let receipt: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            receipt["spans"][0]["copy"]["copy"].clone()
        };

        let mut doc = Document::default();
        doc.push_imported(ImportedCopy::EventWith {
            names: TextList::from_items(vec!["Alice".into()]).unwrap(),
        });
        assert!(parse_span_copy(&doc)["names"].is_object());

        let mut doc = Document::default();
        doc.push_imported(ImportedCopy::EvernoteTags {
            tags: TextList::from_items(vec!["Work".into()]).unwrap(),
        });
        assert!(parse_span_copy(&doc)["tags"].is_object());

        let mut doc = Document::default();
        doc.push_body_summary(SummaryCopy::ListedMoved {
            count: 2,
            facets: FacetsSpec::from_titles(&["Home".into(), "Work".into()], "(earlier)"),
        });
        assert!(parse_span_copy(&doc)["facets"]["rest"].is_object());

        let mut doc = Document::default();
        doc.push_body_summary(SummaryCopy::ListedMoved {
            count: 2,
            facets: FacetsSpec::from_titles(
                &["(earlier)".into(), "Home".into(), "Work".into()],
                "(earlier)",
            ),
        });
        assert!(parse_span_copy(&doc)["facets"]["rest"].is_object());

        let mut doc = Document::default();
        doc.push_message(Message::BodyDay {
            copy: BodyDayCopy::Documents {
                count: 2,
                source: "Oura".into(),
                leading: TextList::from_items(vec!["Home".into()]),
                last: "Work".into(),
            },
        });
        assert!(parse_span_copy(&doc)["leading"].is_object());

        let mut doc = Document::default();
        doc.push_message(Message::BodyDay {
            copy: BodyDayCopy::Experience {
                continuing: false,
                experience: Some("workout".into()),
                name: "running".into(),
                start: "07:00".into(),
                end: "07:30".into(),
                recorder: None,
                words: TextList::from_items(vec!["steady".into()]),
            },
        });
        assert!(parse_span_copy(&doc)["words"].is_object());

        let mut doc = Document::default();
        doc.push_message(Message::BodyDay {
            copy: BodyDayCopy::Words {
                owner: false,
                words: TextList::from_items(vec!["calm".into()]).unwrap(),
            },
        });
        assert!(parse_span_copy(&doc)["words"].is_object());
    }

    #[test]
    fn malformed_text_list_receipts_are_rejected_across_all_readers() {
        use body_day::Copy as BodyDayCopy;
        use body_summary::{Copy as SummaryCopy, FacetsSpec};
        use imported::Copy as ImportedCopy;

        let root = tempfile::tempdir().unwrap();

        let summary_rel = "imports/20261228_140000/summary.md";
        let summary_path = root.path().join(summary_rel);
        std::fs::create_dir_all(summary_path.parent().unwrap()).unwrap();
        let mut summary = Document::default();
        summary.push_body_summary(SummaryCopy::ListedMoved {
            count: 3,
            facets: FacetsSpec::from_titles(
                &["Home".into(), "Work".into(), "Zebra".into()],
                "(earlier)",
            ),
        });
        summary.push_str("\n");
        std::fs::write(&summary_path, summary.as_bytes()).unwrap();
        summary.save_display_receipt_private(&summary_path).unwrap();

        let body_rel = "20261228/body.md";
        let body_path = root.path().join("chronicle").join(body_rel);
        let body_receipt_path = day_projection_receipt(root.path(), &body_path).unwrap();
        std::fs::create_dir_all(body_receipt_path.parent().unwrap()).unwrap();
        let mut body = Document::default();
        body.push_str("- ");
        body.push_message(Message::BodyDay {
            copy: BodyDayCopy::Words {
                owner: true,
                words: TextList::from_items(vec!["alpha".into(), "beta".into()]).unwrap(),
            },
        });
        body.push_str("\n");
        std::fs::write(&body_path, body.as_bytes()).unwrap();
        std::fs::write(
            &body_receipt_path,
            body.display_receipt_bytes().unwrap().unwrap(),
        )
        .unwrap();

        let note_rel = "20261228/import.evernote/140000_60/note_transcript.md";
        let note_path = root.path().join("chronicle").join(note_rel);
        std::fs::create_dir_all(note_path.parent().unwrap()).unwrap();
        let mut note = Document::default();
        note.push_imported(ImportedCopy::EvernoteTags {
            tags: TextList::from_items(vec!["alpha".into(), "beta".into()]).unwrap(),
        });
        note.push_str("\n");
        std::fs::write(&note_path, note.as_bytes()).unwrap();
        note.save_display_receipt_private(&note_path).unwrap();

        // Non-vacuous baseline: every reader and IndexedDisplay chunk projects cleanly.
        let summary_chunks = crate::chunker::format_markdown(&summary).chunks;
        let body_chunks = crate::chunker::format_markdown(&body).chunks;
        let note_chunks = crate::chunker::format_markdown(&note).chunks;
        assert!(project_talent_output(root.path(), &summary_path, &summary, "ja").is_some());
        assert!(project_file(root.path(), &body_path, body.trim(), "ja", None).is_some());
        assert!(project_file(root.path(), &note_path, note.trim(), "ja", None).is_some());
        for (rel, path, doc, chunk) in [
            (summary_rel, &summary_path, &summary, &summary_chunks[0]),
            (body_rel, &body_path, &body, &body_chunks[0]),
            (note_rel, &note_path, &note, &note_chunks[0]),
        ] {
            let stamp = index_stamp(root.path(), path, doc).unwrap();
            let indexed =
                IndexedDisplay::load(root.path(), rel, &stamp, "ja", DisplayUse::Record).unwrap();
            assert!(
                indexed.get(0, &chunk.markdown).is_some(),
                "baseline indexed chunk missing for {rel}"
            );
        }

        let mutate_and_assert_rejected =
            |rel: &str,
             path: &Path,
             receipt_path: &Path,
             doc: &Document,
             talent_reader: bool,
             pointer: &str,
             bad_value: serde_json::Value| {
                let original = std::fs::read(receipt_path).unwrap();
                let mut value: serde_json::Value = serde_json::from_slice(&original).unwrap();
                *value.pointer_mut(pointer).unwrap() = bad_value;
                let mutated = serde_json::to_vec(&value).unwrap();
                std::fs::write(receipt_path, &mutated).unwrap();
                // Prove the mutated receipt still parses for index_stamp (so IndexedDisplay::load
                // reaches Receipt::resolve) and fails Receipt::resolve directly in isolation from
                // Receipt::valid.
                let mutated_stamp = index_stamp(root.path(), path, doc)
                    .expect("mutated receipt still parses for index_stamp");
                assert!(
                    serde_json::from_slice::<Receipt<std::ops::Range<usize>>>(&mutated)
                        .unwrap()
                        .resolve(doc)
                        .is_none(),
                    "Receipt::resolve accepted malformed {rel} ({pointer})"
                );
                if talent_reader {
                    assert!(
                        project_talent_output(root.path(), path, doc, "ja").is_none(),
                        "project_talent_output accepted malformed {rel} ({pointer})"
                    );
                } else {
                    assert!(
                        project_file(root.path(), path, doc.trim(), "ja", None).is_none(),
                        "project_file accepted malformed {rel} ({pointer})"
                    );
                }
                assert!(
                    IndexedDisplay::load(
                        root.path(),
                        rel,
                        &mutated_stamp,
                        "ja",
                        DisplayUse::Record
                    )
                    .is_none(),
                    "IndexedDisplay::load accepted malformed {rel} ({pointer})"
                );
                std::fs::write(receipt_path, original).unwrap();
            };

        let summary_receipt = display_receipt_path(&summary_path);
        let note_receipt = display_receipt_path(&note_path);
        for (rel, path, receipt_path, doc, is_talent, pointer) in [
            (
                summary_rel,
                summary_path.as_path(),
                summary_receipt.as_path(),
                &summary,
                true,
                "/spans/0/copy/copy/facets/rest",
            ),
            (
                body_rel,
                body_path.as_path(),
                body_receipt_path.as_path(),
                &body,
                false,
                "/spans/0/copy/copy/words",
            ),
            (
                note_rel,
                note_path.as_path(),
                note_receipt.as_path(),
                &note,
                false,
                "/spans/0/copy/copy/tags",
            ),
        ] {
            let parsed_receipt: serde_json::Value =
                serde_json::from_slice(&std::fs::read(receipt_path).unwrap()).unwrap();
            let span_len = (parsed_receipt["spans"][0]["end"].as_u64().unwrap()
                - parsed_receipt["spans"][0]["start"].as_u64().unwrap())
                as usize;
            let half = span_len / 2;
            // (a) Empty TextList array
            mutate_and_assert_rejected(
                rel,
                path,
                receipt_path,
                doc,
                is_talent,
                pointer,
                serde_json::json!([]),
            );
            // (b) Out-of-range end offset inside TextList::Items
            mutate_and_assert_rejected(
                rel,
                path,
                receipt_path,
                doc,
                is_talent,
                pointer,
                serde_json::json!([{"start": 0, "end": 9999}]),
            );
            // (c) Overlapping ranges inside the span whose summed length exceeds body.len()
            mutate_and_assert_rejected(
                rel,
                path,
                receipt_path,
                doc,
                is_talent,
                pointer,
                serde_json::json!([
                    {"start": 0, "end": half},
                    {"start": 0, "end": half},
                    {"start": 0, "end": half}
                ]),
            );
        }
    }

    const IMPORTED_TEST_LOCALES: &[&str] = &["ja", "zh-Hans", "my", "th", "fr"];

    fn write_imported_doc(root: &Path, rel: &str, doc: &Document) -> (std::path::PathBuf, String) {
        let path = root.join("chronicle").join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, doc.as_bytes()).unwrap();
        doc.save_display_receipt_private(&path).unwrap();
        let stamp = index_stamp(root, &path, doc).unwrap();
        (path, stamp)
    }

    #[test]
    fn indexed_display_localizes_ics_timed_and_all_day_imported_chunks() {
        use imported::{Copy as ImportedCopy, EventRecurrence, RecurrenceFrequency, WeekdayToken};

        let root = tempfile::tempdir().unwrap();
        let rel = "20260401/import.ics/090000_60/event_transcript.md";
        let mut doc = Document::plain("## Weekly Sync\n".into());
        doc.push_imported(ImportedCopy::EventTimedDuration {
            when: "2026-04-01 09:00 AM – 09:45 AM".into(),
            minutes: 45,
        });
        doc.push_str("\n");
        doc.push_imported(ImportedCopy::EventRepeats {
            recurrence: EventRecurrence {
                frequency: RecurrenceFrequency::Weekly,
                interval: 1,
                by_day: vec![WeekdayToken::Mon, WeekdayToken::Wed],
                by_nth_day: Vec::new(),
                by_month_day: None,
                by_month: Vec::new(),
                count: None,
                until: None,
            },
        });
        doc.push_str("\n");
        doc.push_imported(ImportedCopy::EventWhere {
            location: "**Room 4B** &amp; Hall".into(),
        });
        doc.push_str("\n");
        doc.push_imported(ImportedCopy::EventWith {
            names: TextList::from_items(vec!["Alice".into(), "Doe, Jane".into(), "Bob".into()])
                .unwrap(),
        });
        doc.push_str("\n\nDiscuss Q2 roadmap.\n\n## Offsite\n");
        doc.push_imported(ImportedCopy::EventAllDay {
            date: "2026-04-02".into(),
            days: 1,
        });
        doc.push_str("\n\n## Conference\n");
        doc.push_imported(ImportedCopy::EventAllDay {
            date: "2026-04-10".into(),
            days: 3,
        });
        doc.push_str("\n");

        let (_path, stamp) = write_imported_doc(root.path(), rel, &doc);
        let chunks = crate::chunker::format_markdown(&doc).chunks;
        assert_eq!(
            chunks.len(),
            4,
            "expected metadata, body, all-day, multi-day chunks"
        );

        for &locale in IMPORTED_TEST_LOCALES {
            let loaded = IndexedDisplay::load(root.path(), rel, &stamp, locale, DisplayUse::Record)
                .unwrap_or_else(|| panic!("{locale}: IndexedDisplay::load returned None"));
            let meta = loaded.get(0, &chunks[0].markdown).unwrap_or_else(|| {
                panic!("{locale}: timed event metadata chunk fell back to None")
            });
            let expected_with =
                solstone_core_window_catalog::list(locale, &["Alice", "Doe, Jane", "Bob"]);
            assert!(meta.contains(&expected_with), "{locale}: {meta}");
            assert!(meta.contains("Room 4B & Hall"), "{locale}: {meta}");
            assert!(
                !meta.contains("**"),
                "{locale}: leaked bold syntax in {meta}"
            );
            assert!(
                !meta.contains("Where:"),
                "{locale}: English label remained in {meta}"
            );

            // Pure owner body paragraph has no receipt spans, so None is expected.
            assert!(
                loaded.get(1, &chunks[1].markdown).is_none(),
                "{locale}: plain body"
            );

            let all_day = loaded
                .get(2, &chunks[2].markdown)
                .unwrap_or_else(|| panic!("{locale}: all-day chunk fell back to None"));
            assert!(all_day.contains("2026-04-02"), "{locale}: {all_day}");
            assert!(!all_day.contains("(all day)"), "{locale}: {all_day}");
            assert!(!all_day.contains("**"), "{locale}: {all_day}");

            let multi_day = loaded
                .get(3, &chunks[3].markdown)
                .unwrap_or_else(|| panic!("{locale}: multi-day chunk fell back to None"));
            assert!(multi_day.contains("2026-04-10"), "{locale}: {multi_day}");
            assert!(!multi_day.contains("(3 days)"), "{locale}: {multi_day}");
            assert!(!multi_day.contains("**"), "{locale}: {multi_day}");
        }
    }

    #[test]
    fn indexed_display_localizes_pdf_imported_chunks_and_blockquotes_at_chunk_start() {
        use imported::{Copy as ImportedCopy, RasterNote};

        let root = tempfile::tempdir().unwrap();
        let rel = "20260401/import.pdf/100000_60/document_transcript.md";
        let mut doc = Document::plain("# Quarterly Report\n\n".into());
        doc.push_imported(ImportedCopy::DocumentType);
        doc.push_str("\n");
        doc.push_imported(ImportedCopy::DocumentPages { count: 3 });
        doc.push_str("\n");
        doc.push_imported(ImportedCopy::DocumentDate {
            date: "2026-04-01".into(),
            source: "metadata".into(),
        });
        doc.push_str("\n");
        doc.push_imported(ImportedCopy::DocumentExtraction {
            engine: Some("local".into()),
            text_layer: 1,
            recognized: Some(0),
            model_extracted: 1,
            unavailable: 1,
            pages: 3,
            image_described: 1,
            model_calls: 2,
        });
        doc.push_str("\n\n");
        doc.push_imported(ImportedCopy::DocumentWorkerWarnings);
        doc.push_str("\n- slow page 2\n- trimmed scan\n\n---\n\n");
        doc.push_imported(ImportedCopy::DocumentPageHeading { page: 1 });
        doc.push_str("\n\nText layer body.\n\n");
        doc.push_imported(ImportedCopy::DocumentImageDescription {
            page: 1,
            keep_raster: true,
        });
        doc.push_str("\n> Bar chart of quarterly totals.\n\n");
        doc.push_imported(ImportedCopy::DocumentPageHeading { page: 2 });
        doc.push_str("\n\n");
        doc.push_imported(ImportedCopy::DocumentModelExtracted {
            page: 2,
            keep_raster: false,
        });
        doc.push_str("\n> Extracted scan text.\n\n");
        doc.push_imported(ImportedCopy::DocumentPageHeading { page: 3 });
        doc.push_str("\n\n");
        doc.push_imported(ImportedCopy::DocumentPageTextUnavailable {
            reason: "encrypted".into(),
            raster: RasterNote::Preserved { page: 3 },
        });
        doc.push_str("\n\n");
        doc.push_imported(ImportedCopy::DocumentImageDescriptionUnavailable {
            reason: "skipped".into(),
            raster: RasterNote::Stripped,
        });
        doc.push_str("\n");

        let (_path, stamp) = write_imported_doc(root.path(), rel, &doc);
        let chunks = crate::chunker::format_markdown(&doc).chunks;
        assert_eq!(chunks.len(), 8);

        // Also test a blockquote span right at chunk start (mark_pos < raw_offset) with no heading.
        let bare_rel = "20260401/import.pdf/100500_60/document_transcript.md";
        let mut bare = Document::default();
        bare.push_imported(ImportedCopy::DocumentModelExtracted {
            page: 1,
            keep_raster: false,
        });
        bare.push_str("\n> Standalone extracted line.\n");
        let (_bare_path, bare_stamp) = write_imported_doc(root.path(), bare_rel, &bare);
        let bare_chunks = crate::chunker::format_markdown(&bare).chunks;
        assert_eq!(bare_chunks.len(), 1);

        for &locale in IMPORTED_TEST_LOCALES {
            let loaded = IndexedDisplay::load(root.path(), rel, &stamp, locale, DisplayUse::Record)
                .unwrap_or_else(|| panic!("{locale}: PDF IndexedDisplay::load returned None"));
            for (i, chunk) in chunks.iter().enumerate() {
                let shown = loaded.get(i as i64, &chunk.markdown).unwrap_or_else(|| {
                    panic!(
                        "{locale}: PDF chunk {i} fell back to None:\n{}",
                        chunk.markdown
                    )
                });
                assert_ne!(
                    shown,
                    chunk.markdown.trim(),
                    "{locale}: chunk {i} did not localize"
                );
                assert!(
                    !shown.contains("**"),
                    "{locale}: chunk {i} leaked bold syntax: {shown}"
                );
                assert!(
                    !shown.contains("Type: Document"),
                    "{locale}: chunk {i}: {shown}"
                );
                assert!(
                    !shown.contains("Worker warnings:"),
                    "{locale}: chunk {i}: {shown}"
                );
                assert!(
                    !shown.contains("model-extracted from page image"),
                    "{locale}: chunk {i}"
                );
                assert!(
                    !shown.contains("image description — model-generated"),
                    "{locale}: chunk {i}"
                );
                assert!(
                    !shown.contains("page text unavailable"),
                    "{locale}: chunk {i}"
                );
                assert!(
                    !shown.contains("image description unavailable"),
                    "{locale}: chunk {i}"
                );
            }
            assert!(
                loaded
                    .get(1, &chunks[1].markdown)
                    .unwrap()
                    .contains("slow page 2")
            );
            assert!(
                loaded
                    .get(2, &chunks[2].markdown)
                    .unwrap()
                    .contains("trimmed scan")
            );
            assert!(
                loaded
                    .get(3, &chunks[3].markdown)
                    .unwrap()
                    .contains("Text layer body.")
            );
            assert!(
                loaded
                    .get(4, &chunks[4].markdown)
                    .unwrap()
                    .contains("Bar chart of quarterly totals.")
            );
            assert!(
                loaded
                    .get(5, &chunks[5].markdown)
                    .unwrap()
                    .contains("Extracted scan text.")
            );

            let bare_loaded = IndexedDisplay::load(
                root.path(),
                bare_rel,
                &bare_stamp,
                locale,
                DisplayUse::Record,
            )
            .unwrap_or_else(|| panic!("{locale}: bare blockquote load returned None"));
            let bare_shown = bare_loaded
                .get(0, &bare_chunks[0].markdown)
                .unwrap_or_else(|| panic!("{locale}: bare blockquote chunk fell back to None"));
            assert!(
                bare_shown.contains("Standalone extracted line."),
                "{locale}: {bare_shown}"
            );
            assert!(
                !bare_shown.contains("model-extracted from page image"),
                "{locale}: {bare_shown}"
            );
        }
    }

    #[test]
    fn indexed_display_localizes_image_imported_chunks_including_empty_and_escaped_reason() {
        use imported::Copy as ImportedCopy;

        let root = tempfile::tempdir().unwrap();
        for (idx, reason) in ["", "model &lt;busy&gt;"].iter().enumerate() {
            let rel = format!("20260401/import.image/110{idx}00_60/image_transcript.md");
            let mut doc = Document::plain("# Desk Photo\n\n".into());
            doc.push_imported(ImportedCopy::ImageType);
            doc.push_str("\n");
            doc.push_imported(ImportedCopy::ImageFormat {
                format: "PNG".into(),
            });
            doc.push_str("\n");
            doc.push_imported(ImportedCopy::ImageDimensions {
                width: 1920,
                height: 1080,
            });
            doc.push_str("\n");
            doc.push_imported(ImportedCopy::ImageDate {
                date: "2026-04-01".into(),
            });
            doc.push_str("\n\n");
            doc.push_imported(ImportedCopy::ImageCaption);
            doc.push_str("\nMorning desk setup.\n\n---\n\n");
            doc.push_imported(ImportedCopy::ImageDescriptionHeader);
            doc.push_str("\n");
            doc.push_imported(ImportedCopy::ImageDescriptionUnavailable {
                reason: (*reason).into(),
            });
            doc.push_str("\n");

            let (_path, stamp) = write_imported_doc(root.path(), &rel, &doc);
            let chunks = crate::chunker::format_markdown(&doc).chunks;
            assert_eq!(
                chunks.len(),
                3,
                "metadata, caption, unavailable description"
            );

            for &locale in IMPORTED_TEST_LOCALES {
                let loaded =
                    IndexedDisplay::load(root.path(), &rel, &stamp, locale, DisplayUse::Record)
                        .unwrap_or_else(|| panic!("{locale}: Image load returned None"));
                for (i, chunk) in chunks.iter().enumerate() {
                    let shown = loaded.get(i as i64, &chunk.markdown).unwrap_or_else(|| {
                        panic!("{locale} (reason={reason:?}): chunk {i} fell back to None")
                    });
                    assert_ne!(shown, chunk.markdown.trim(), "{locale}: chunk {i}");
                    assert!(!shown.contains("**"), "{locale}: chunk {i}: {shown}");
                }
                let caption = loaded.get(1, &chunks[1].markdown).unwrap();
                assert!(
                    caption.contains("Morning desk setup."),
                    "{locale}: {caption}"
                );
                let desc = loaded.get(2, &chunks[2].markdown).unwrap();
                assert!(
                    !desc.contains("image description — model-derived"),
                    "{locale}: {desc}"
                );
                assert!(!desc.contains("unavailable —"), "{locale}: {desc}");
                if !reason.is_empty() {
                    assert!(desc.contains("model < busy >"), "{locale}: {desc}");
                }
            }
        }
    }

    #[test]
    fn indexed_display_localizes_evernote_imported_chunks_with_entities_and_inline_markdown() {
        use imported::Copy as ImportedCopy;

        let root = tempfile::tempdir().unwrap();
        let rel = "20260401/import.evernote/120000_60/note_transcript.md";
        let mut doc = Document::plain("Project notes.\n\n".into());
        doc.push_imported(ImportedCopy::EvernoteTags {
            tags: TextList::from_items(vec!["`x".into(), "<c>".into(), "y`".into()]).unwrap(),
        });
        doc.push_str("\n\n");
        doc.push_imported(ImportedCopy::EvernoteAuthor {
            author: "Ada &amp; Bob".into(),
        });
        doc.push_str("\n\n");
        doc.push_imported(ImportedCopy::EvernoteUrl {
            url: "https://example.test/a&amp;b".into(),
        });
        doc.push_str("\n\n- [ ] ");
        doc.push_imported(ImportedCopy::EvernoteTaskDue {
            title: "&lt;fix&gt; parser".into(),
            due: "2026-04-05".into(),
        });
        doc.push_str("\n\n- [x] ");
        doc.push_imported(ImportedCopy::EvernoteTaskDue {
            title: "**Urgent:** check".into(),
            due: "2026-04-06".into(),
        });
        doc.push_str("\n\n- [ ] ");
        doc.push_imported(ImportedCopy::EvernoteTaskDue {
            title: "**(urgent)**".into(),
            due: "2026-04-07".into(),
        });
        doc.push_str("\n\n- [ ] ");
        doc.push_imported(ImportedCopy::EvernoteTaskDue {
            title: "1. **Buy** milk".into(),
            due: "2026-04-08".into(),
        });
        doc.push_str("\n\n- [x] ");
        doc.push_imported(ImportedCopy::EvernoteTaskDue {
            title: "- **item** check".into(),
            due: "2026-04-09".into(),
        });
        doc.push_str("\n");

        let (_path, stamp) = write_imported_doc(root.path(), rel, &doc);
        let chunks = crate::chunker::format_markdown(&doc).chunks;
        assert_eq!(
            chunks.len(),
            8,
            "body, tags, author, and 5 task items (with URL repeated as intro)"
        );

        for &locale in IMPORTED_TEST_LOCALES {
            let loaded = IndexedDisplay::load(root.path(), rel, &stamp, locale, DisplayUse::Record)
                .unwrap_or_else(|| panic!("{locale}: Evernote load returned None"));
            assert!(
                loaded.get(0, &chunks[0].markdown).is_none(),
                "{locale}: plain note body"
            );

            let tags_chunk = loaded
                .get(1, &chunks[1].markdown)
                .unwrap_or_else(|| panic!("{locale}: Evernote tags chunk fell back to None"));
            let expected_tags = solstone_core_window_catalog::list(locale, &["x", "<c>", "y"]);
            assert_ne!(
                tags_chunk,
                chunks[1].markdown.trim(),
                "{locale}: {tags_chunk}"
            );
            assert!(!tags_chunk.contains("tags:"), "{locale}: {tags_chunk}");
            assert!(
                tags_chunk.contains(&expected_tags),
                "{locale}: expected tags \"{expected_tags}\" in: {tags_chunk}"
            );

            let author_chunk = loaded
                .get(2, &chunks[2].markdown)
                .unwrap_or_else(|| panic!("{locale}: Evernote author chunk fell back to None"));
            assert_ne!(
                author_chunk,
                chunks[2].markdown.trim(),
                "{locale}: {author_chunk}"
            );
            assert!(
                !author_chunk.contains("author:"),
                "{locale}: {author_chunk}"
            );
            assert!(
                author_chunk.contains("Ada & Bob"),
                "{locale}: {author_chunk}"
            );

            for (i, chunk) in chunks.iter().enumerate().take(8).skip(3) {
                let shown = loaded.get(i as i64, &chunk.markdown).unwrap_or_else(|| {
                    panic!(
                        "{locale}: Evernote task chunk {i} fell back to None:\n{}",
                        chunk.markdown
                    )
                });
                assert!(
                    shown.contains("https://example.test/a & b"),
                    "{locale}: task {i}: {shown}"
                );
                assert!(
                    !shown.contains(", due 2026-04-"),
                    "{locale}: task {i}: {shown}"
                );
                assert!(
                    !shown.contains("**"),
                    "{locale}: task {i} leaked bold syntax: {shown}"
                );
                assert!(
                    !shown.contains('\u{2068}') && !shown.contains('\u{2069}'),
                    "{locale}: task {i} leaked Fluent isolates: {shown:?}"
                );
            }
            let entity_task = loaded.get(3, &chunks[3].markdown).unwrap();
            assert!(
                entity_task.contains("< fix > parser"),
                "{locale}: {entity_task}"
            );
            let urgent_task = loaded.get(4, &chunks[4].markdown).unwrap();
            assert!(
                urgent_task.contains("Urgent: check"),
                "{locale}: {urgent_task}"
            );
            assert!(
                !urgent_task.contains("  Urgent:"),
                "{locale}: stray double space in {urgent_task:?}"
            );
            let paren_task = loaded.get(5, &chunks[5].markdown).unwrap();
            assert!(paren_task.contains("(urgent)"), "{locale}: {paren_task}");
            let numbered_task = loaded.get(6, &chunks[6].markdown).unwrap();
            assert!(
                numbered_task.contains("1. Buy milk"),
                "{locale}: {numbered_task}"
            );
            let dashed_task = loaded.get(7, &chunks[7].markdown).unwrap();
            assert!(
                dashed_task.contains("- item check"),
                "{locale}: {dashed_task}"
            );
        }
    }

    #[test]
    fn indexed_display_localizes_daylio_fields_nested_markers_headings_and_unanchorable_spans() {
        use imported::Copy as ImportedCopy;

        let root = tempfile::tempdir().unwrap();
        let rel = "20260401/import.daylio/130000_60/note_transcript.md";
        let mut doc = Document::default();
        doc.push_imported(ImportedCopy::DaylioMood {
            mood: "great".into(),
        });
        doc.push_str("\n\n");
        doc.push_imported(ImportedCopy::DaylioActivities {
            activities: "walk, tea".into(),
        });
        doc.push_str("\n\n");
        for (sep, name, value) in [
            ("\n\n", "Sleep", "8h"),
            ("\n\n---\n\n", "&lt;a&gt;", "&lt;b&gt;"),
            ("\n\n---\n\n", "1. Goal", "Walk"),
            ("\n\n", "- 1. Goal", "Stretch"),
            ("\n\n", "> 1. Goal", "Read"),
            ("\n\n", "1.\nGoal", "Journal"),
            ("\n\n", "&lt;&gt;", "&lt;&gt;"),
        ] {
            doc.push_imported(ImportedCopy::DaylioField {
                name: name.into(),
                value: value.into(),
            });
            doc.push_str(sep);
        }
        // Anchored heading followed by an un-anchorable DaylioField in the same chunk.
        doc.push_imported(ImportedCopy::DocumentPageHeading { page: 9 });
        doc.push_str("\n\n");
        doc.push_imported(ImportedCopy::DaylioField {
            name: "&lt;&gt;".into(),
            value: "&lt;&gt;".into(),
        });
        doc.push_str("\n\n");
        // Raw heading DaylioField followed by a body paragraph.
        doc.push_imported(ImportedCopy::DaylioField {
            name: "# A".into(),
            value: "b".into(),
        });
        doc.push_str("\n\nPlain follow-up.\n\n");
        // Bold heading DaylioField followed by a body paragraph: must fail closed cleanly.
        doc.push_imported(ImportedCopy::DaylioField {
            name: "# **A**".into(),
            value: "b".into(),
        });
        doc.push_str("\n\nAfter bold heading.\n");

        let (_path, stamp) = write_imported_doc(root.path(), rel, &doc);
        let chunks = crate::chunker::format_markdown(&doc).chunks;
        assert_eq!(chunks.len(), 12);

        for &locale in IMPORTED_TEST_LOCALES {
            let loaded = IndexedDisplay::load(root.path(), rel, &stamp, locale, DisplayUse::Record)
                .unwrap_or_else(|| panic!("{locale}: Daylio load returned None"));

            // Chunks 0..=7: Mood, Activities, Sleep, &lt;a&gt;, 1. Goal, - 1. Goal, > 1. Goal, 1.\nGoal
            for (i, chunk) in chunks.iter().enumerate().take(8) {
                let shown = loaded.get(i as i64, &chunk.markdown).unwrap_or_else(|| {
                    panic!(
                        "{locale}: Daylio chunk {i} fell back to None:\n{}",
                        chunk.markdown
                    )
                });
                if i >= 3 {
                    assert!(
                        !shown.contains('\u{2068}') && !shown.contains('\u{2069}'),
                        "{locale}: normalized chunk {i} leaked isolates: {shown:?}"
                    );
                }
            }
            let mood_chunk = loaded.get(0, &chunks[0].markdown).unwrap();
            assert_ne!(
                mood_chunk,
                chunks[0].markdown.trim(),
                "{locale}: {mood_chunk}"
            );
            assert!(
                !mood_chunk.contains("mood in Daylio"),
                "{locale}: {mood_chunk}"
            );
            let activities_chunk = loaded.get(1, &chunks[1].markdown).unwrap();
            assert_ne!(
                activities_chunk,
                chunks[1].markdown.trim(),
                "{locale}: {activities_chunk}"
            );
            assert!(
                !activities_chunk.contains("activities in Daylio"),
                "{locale}: {activities_chunk}"
            );
            assert!(
                loaded
                    .get(3, &chunks[3].markdown)
                    .unwrap()
                    .contains("< a >"),
                "{locale}"
            );
            assert!(
                loaded
                    .get(3, &chunks[3].markdown)
                    .unwrap()
                    .contains("< b >"),
                "{locale}"
            );
            assert!(
                loaded.get(4, &chunks[4].markdown).unwrap().contains("Goal"),
                "{locale}"
            );
            assert!(
                loaded
                    .get(5, &chunks[5].markdown)
                    .unwrap()
                    .contains("Stretch"),
                "{locale}"
            );
            assert!(
                loaded.get(6, &chunks[6].markdown).unwrap().contains("Read"),
                "{locale}"
            );
            assert!(
                loaded
                    .get(7, &chunks[7].markdown)
                    .unwrap()
                    .contains("Journal"),
                "{locale}"
            );

            // Chunk 8: standalone un-anchorable DaylioField "&lt;&gt;: &lt;&gt;" returns None without aborting file.
            assert!(
                loaded.get(8, &chunks[8].markdown).is_none(),
                "{locale}: standalone un-anchorable chunk should return None"
            );

            // Chunk 9: anchored heading + un-anchorable DaylioField localizes heading while keeping "< >: < >" verbatim.
            let mixed = loaded.get(9, &chunks[9].markdown).unwrap_or_else(|| {
                panic!("{locale}: heading + un-anchorable chunk fell back to None")
            });
            assert!(
                !mixed.contains("## Page 9"),
                "{locale}: heading did not localize: {mixed}"
            );
            assert!(
                mixed.contains("< > : < >"),
                "{locale}: un-anchorable body must stay verbatim: {mixed}"
            );

            // Chunk 10: raw heading "# A: b" followed by paragraph localizes cleanly without leading \u{2068}.
            let raw_heading = loaded
                .get(10, &chunks[10].markdown)
                .unwrap_or_else(|| panic!("{locale}: raw heading chunk fell back to None"));
            assert!(
                raw_heading.starts_with("# A"),
                "{locale}: raw heading must start with \"# A\" (no leading isolate): {raw_heading:?}"
            );
            assert!(
                raw_heading.contains("Plain follow-up."),
                "{locale}: {raw_heading}"
            );

            // Chunk 11: bold heading "# **A**: b" fails closed to None without aborting sibling chunks.
            assert!(
                loaded.get(11, &chunks[11].markdown).is_none(),
                "{locale}: bold heading chunk must fail closed to None"
            );
        }
    }

    #[test]
    fn indexed_display_localizes_body_summary_bullet_spans() {
        use body_summary::{
            Copy as SummaryCopy, KnownMetric, KnownStage, MetricLabel, OuraHoleKind,
            OuraRefusalCopy, StageLabel,
        };

        let root = tempfile::tempdir().unwrap();
        let rel = "imports/20260401_140000/summary.md";
        let path = root.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();

        let mut doc = Document::default();
        doc.push_body_summary(SummaryCopy::Heading {
            source: "Oura".into(),
        });
        doc.push_str("\n\n");
        doc.push_body_summary(SummaryCopy::SectionFromOura);
        doc.push_str("\n\n");
        doc.push_body_summary(SummaryCopy::MetricCountBullet {
            metric: MetricLabel::Known {
                metric: KnownMetric::DailySleep,
            },
            count: 5,
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::StageCountBullet {
            metric: Some(MetricLabel::Known {
                metric: KnownMetric::Heartrate,
            }),
            stage: StageLabel::Known {
                stage: KnownStage::Time,
            },
            count: 2,
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::UnsureBullet {
            endpoint: MetricLabel::Known {
                metric: KnownMetric::DailyReadiness,
            },
            count: 2,
            days: "2026-03-01, 2026-03-02 and 2026-03-04".into(),
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::OuraHoleLine {
            endpoint: MetricLabel::Known {
                metric: KnownMetric::DailyActivity,
            },
            place: "2026-03-05".into(),
            reason: OuraHoleKind::Deferred,
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::OuraReadLine {
            endpoint: MetricLabel::Known {
                metric: KnownMetric::DailySleep,
            },
            heartrate: false,
            count: 3,
            from: "2026-03-01".into(),
            to: "2026-03-03".into(),
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::OuraEmptyLine {
            endpoint: MetricLabel::Known {
                metric: KnownMetric::DailySpo2,
            },
            heartrate: false,
            from: "2026-03-01".into(),
            to: "2026-03-03".into(),
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::OuraRefusedLine {
            endpoint: MetricLabel::Known {
                metric: KnownMetric::Tags,
            },
            why: OuraRefusalCopy::Named {
                scopes: "\"daily\" and \"tag\"".into(),
            },
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::OuraRefusedPartWayLine {
            endpoint: MetricLabel::Known {
                metric: KnownMetric::Session,
            },
            heartrate: false,
            through: "2026-03-02".into(),
            why: OuraRefusalCopy::NotNamed,
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::OuraFailedLine {
            endpoint: MetricLabel::Known {
                metric: KnownMetric::Workout,
            },
            error: "timeout".into(),
        });
        doc.push_str("\n");
        doc.push_body_summary(SummaryCopy::OuraFailedPartWayLine {
            endpoint: MetricLabel::Known {
                metric: KnownMetric::Heartrate,
            },
            heartrate: true,
            through: "2026-03-02T12:00:00Z".into(),
            error: "reset".into(),
        });
        doc.push_str("\n");

        std::fs::write(&path, doc.as_bytes()).unwrap();
        doc.save_display_receipt_private(&path).unwrap();
        let stamp = index_stamp(root.path(), &path, &doc).unwrap();
        let chunks = crate::chunker::format_markdown(&doc).chunks;
        assert_eq!(chunks.len(), 10, "10 bullet items under heading");

        for &locale in IMPORTED_TEST_LOCALES {
            let loaded = IndexedDisplay::load(root.path(), rel, &stamp, locale, DisplayUse::Record)
                .unwrap_or_else(|| panic!("{locale}: body_summary load returned None"));
            for (i, chunk) in chunks.iter().enumerate() {
                let shown = loaded.get(i as i64, &chunk.markdown).unwrap_or_else(|| {
                    panic!(
                        "{locale}: body_summary bullet chunk {i} fell back to None:\n{}",
                        chunk.markdown
                    )
                });
                assert_ne!(
                    shown,
                    chunk.markdown.trim(),
                    "{locale}: bullet {i} unchanged"
                );
                assert!(
                    !shown.contains("## From Oura"),
                    "{locale}: bullet {i}: {shown}"
                );
                assert!(
                    !shown.contains("empty: nothing for"),
                    "{locale}: bullet {i}: {shown}"
                );
                assert!(
                    !shown.contains("Oura moved this to the other side"),
                    "{locale}: bullet {i}: {shown}"
                );
            }
        }
    }

    #[test]
    fn indexed_display_imported_preserves_literal_twins_rejects_tamper_and_isolates_oversized_split_chunks()
     {
        use imported::Copy as ImportedCopy;

        let root = tempfile::tempdir().unwrap();
        // 1. Literal twin preservation & tamper rejection.
        let twin_rel = "20260401/import.pdf/150000_60/document_transcript.md";
        let mut twin = Document::plain("# Twin Test\n\n".into());
        twin.push_imported(ImportedCopy::DocumentType);
        twin.push_str("\nType: Document\n");
        let (twin_path, twin_stamp) = write_imported_doc(root.path(), twin_rel, &twin);
        let twin_chunks = crate::chunker::format_markdown(&twin).chunks;
        assert_eq!(twin_chunks.len(), 1);

        let loaded =
            IndexedDisplay::load(root.path(), twin_rel, &twin_stamp, "ja", DisplayUse::Record)
                .expect("twin load");
        let shown = loaded.get(0, &twin_chunks[0].markdown).expect("twin chunk");
        assert!(
            shown.ends_with("\nType: Document"),
            "literal twin must stay English: {shown}"
        );
        assert!(
            !shown.starts_with("# Twin Test\n\nType: Document\n"),
            "receipt-owned span must localize: {shown}"
        );

        let sibling = display_receipt_path(&twin_path);
        let orig_receipt = std::fs::read(&sibling).unwrap();
        let mut tampered: serde_json::Value = serde_json::from_slice(&orig_receipt).unwrap();
        tampered["spans"][0]["end"] = 1u64.into();
        std::fs::write(&sibling, serde_json::to_vec(&tampered).unwrap()).unwrap();
        assert!(
            IndexedDisplay::load(root.path(), twin_rel, &twin_stamp, "ja", DisplayUse::Record)
                .is_none(),
            "tampered receipt must fail closed"
        );

        // 2. Oversized span (>4096 chars) splits into two chunks: BOTH fail closed while sibling localizes.
        let split_rel = "20260401/import.daylio/151000_60/note_transcript.md";
        let long_value = std::iter::repeat_n("word", 1050)
            .collect::<Vec<_>>()
            .join(" ");
        assert!(long_value.chars().count() > 4096);
        let mut split_doc = Document::default();
        split_doc.push_imported(ImportedCopy::DaylioField {
            name: "Journal".into(),
            value: long_value,
        });
        split_doc.push_str("\n\n");
        split_doc.push_imported(ImportedCopy::DaylioMood {
            mood: "calm".into(),
        });
        split_doc.push_str("\n");

        let (_split_path, split_stamp) = write_imported_doc(root.path(), split_rel, &split_doc);
        let split_chunks = crate::chunker::format_markdown(&split_doc).chunks;
        assert_eq!(
            split_chunks.len(),
            3,
            "oversized span splits into 2 chunks plus 1 sibling chunk"
        );
        for &locale in IMPORTED_TEST_LOCALES {
            let loaded = IndexedDisplay::load(
                root.path(),
                split_rel,
                &split_stamp,
                locale,
                DisplayUse::Record,
            )
            .unwrap_or_else(|| panic!("{locale}: split file load returned None"));
            assert!(
                loaded.get(0, &split_chunks[0].markdown).is_none(),
                "{locale}: first half of oversized split span must fail closed"
            );
            assert!(
                loaded.get(1, &split_chunks[1].markdown).is_none(),
                "{locale}: second half of oversized split span must fail closed"
            );
            let sibling_chunk = loaded
                .get(2, &split_chunks[2].markdown)
                .unwrap_or_else(|| panic!("{locale}: unaffected sibling chunk must localize"));
            assert_ne!(
                sibling_chunk,
                split_chunks[2].markdown.trim(),
                "{locale}: {sibling_chunk}"
            );
            assert!(
                sibling_chunk.contains("calm") && !sibling_chunk.contains("mood in Daylio"),
                "{locale}: {sibling_chunk}"
            );
        }
    }
}
