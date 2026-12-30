// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Rendering a planned conversation export (ChatGPT, Claude, Gemini) for saving.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};
use solstone_core_import::RegistrySource;

use crate::ImportPlan;
use crate::save::{RenderedImport, SegmentFile};

/// The transcript file a conversation segment carries.
pub(crate) const TRANSCRIPT_FILE: &str = "conversation_transcript.jsonl";

/// One line of an imported exchange. Search and the transcript page read `start`
/// and `speaker`, so a line without them holds no words anyone can find.
pub(crate) fn exchange_row(
    start: &str,
    speaker: &str,
    text: &str,
    source_ms: i64,
    sent_at: Option<jiff::Timestamp>,
    is_owner: Option<bool>,
) -> Value {
    json!({
        "start": start,
        "speaker": speaker,
        "text": text,
        "source": "import",
        "source_ms": source_ms,
        "sent_at": sent_at.map(|time| time.to_string()),
        "is_owner": is_owner,
    })
}

/// Render each planned segment as a transcript, and each conversation as one browsable item.
#[must_use]
pub fn render(source: RegistrySource, plan: ImportPlan, import_id: &str) -> RenderedImport {
    let mut threads: BTreeMap<usize, Thread> = BTreeMap::new();
    let mut files = Vec::with_capacity(plan.segments.len());
    for segment in &plan.segments {
        let mut header = Map::new();
        header.insert("imported".to_owned(), json!({ "id": import_id }));
        if let Some(model) = &segment.model_slug {
            header.insert("model".to_owned(), Value::String(model.clone()));
        }
        let sent_times = segment.entries.iter().filter_map(|entry| entry.sent_at);
        if let (Some(first), Some(last)) = (sent_times.clone().min(), sent_times.max()) {
            header.insert("first_sent_at".into(), json!(first.to_string()));
            header.insert("last_sent_at".into(), json!(last.to_string()));
        } else if let Some(first) = segment.entries.first()
            && segment
                .entries
                .iter()
                .all(|e| e.thread == first.thread && e.source_ms == first.source_ms)
            && let Ok(shared) = jiff::Timestamp::from_millisecond(first.source_ms)
        {
            header.insert("shared_at".into(), json!(shared.to_string()));
        }
        let mut contents = Value::Object(header).to_string();
        contents.push('\n');
        for entry in &segment.entries {
            // Imported user-side messages belong to the journal owner.
            let speaker = if entry.speaker == "Human" {
                "You"
            } else {
                &entry.speaker
            };
            let mut row = exchange_row(
                &entry.start,
                speaker,
                &entry.text,
                entry.source_ms,
                entry.sent_at,
                match entry.speaker.as_str() {
                    "Human" => Some(true),
                    "Assistant" => Some(false),
                    _ => None,
                },
            );
            if entry.speaker == "Unknown" {
                row["speaker_role"] = json!("unknown");
            }
            if let Some(thread) = plan.threads.get(entry.thread) {
                if let Some(id) = &thread.id {
                    row["conversation_id"] = json!(id);
                }
                if let Some(url) = &thread.url {
                    row["conversation_url"] = json!(url);
                }
            }
            contents.push_str(&row.to_string());
            contents.push('\n');

            let thread = threads.entry(entry.thread).or_insert_with(|| Thread {
                date: segment.day.clone(),
                ..Thread::default()
            });
            thread.messages += 1;
            if thread.preview.is_none() && entry.speaker == "Human" {
                thread.preview = Some(entry.text.chars().take(200).collect());
            }
            let key = (segment.day.clone(), segment.segment_key.clone());
            if thread.segments.last() != Some(&key) {
                thread.segments.push(key);
            }
        }
        files.push(SegmentFile {
            day: segment.day.clone(),
            segment: segment.segment_key.clone(),
            name: TRANSCRIPT_FILE.to_owned(),
            calendar: false,
            contents,
            units: segment.entries.len() as u64,
            display_receipt: None,
        });
    }

    let stream = format!("import.{}", source.name());
    let mut ordered = threads.into_iter().collect::<Vec<_>>();
    ordered.sort_by(|(_, left), (_, right)| left.segments.first().cmp(&right.segments.first()));
    let items = ordered
        .into_iter()
        .map(|(index, thread)| {
            let reference = &plan.threads[index];
            let mut item = json!({
                "id": format!("conv-{index}"),
                "title": reference.title,
                "date": thread.date,
                "type": "conversation",
                "preview": thread.preview.unwrap_or_default(),
                "meta": { "message_count": thread.messages },
                "segments": thread
                    .segments
                    .iter()
                    .map(|(day, key)| json!({ "day": day, "key": key, "stream": stream }))
                    .collect::<Vec<_>>(),
            });
            if let Some(id) = &reference.id {
                item["meta"]["conversation_id"] = json!(id);
            }
            if let Some(url) = &reference.url {
                item["meta"]["conversation_url"] = json!(url);
            }
            if let Some(fallback) = reference.title_fallback {
                let (kind, number) = match fallback {
                    crate::shared::ThreadTitleFallback::Conversation(n) => {
                        ("conversation_numbered", n)
                    }
                    crate::shared::ThreadTitleFallback::Activity(n) => ("activity_numbered", n),
                };
                item["display"] = json!({ "title_fallback": kind, "number": number });
            }
            item
        })
        .collect::<Vec<_>>();

    RenderedImport {
        previous_text: Default::default(),
        calendar_counts: Default::default(),
        skipped: plan.skipped.len(),
        source,
        summary: crate::save::conversations_summary(
            plan.item_count,
            items.len(),
            plan.affected_days.len(),
        ),
        entries: plan.item_count,
        files,
        items,
    }
}

/// One saved line of a conversation, read to compare it.
struct Message<'a> {
    line: &'a str,
    text: String,
    owner: bool,
    speaker: String,
    start: String,
    source_ms: Option<i64>,
    conversation: Option<String>,
    sent_at: Option<jiff::Timestamp>,
}

impl<'a> Message<'a> {
    /// Nothing for the header, or a line that can't be read.
    fn read(line: &'a str) -> Option<Self> {
        let row: Value = serde_json::from_str(line).ok()?;
        let field = |name: &str| row.get(name)?.as_str().map(str::to_owned);
        let speaker = field("speaker")?;
        Some(Self {
            line,
            text: field("text")?,
            // Imports once called the owner "Human".
            owner: matches!(speaker.as_str(), "You" | "Human"),
            speaker,
            start: field("start")?,
            source_ms: row.get("source_ms").and_then(Value::as_i64),
            conversation: field("conversation_id"),
            sent_at: field("sent_at").and_then(|time| time.parse().ok()),
        })
    }

    /// The same words from the same speaker, at the same moment of the same
    /// conversation. Earlier imports kept neither the instant nor the conversation.
    fn is(&self, other: &Self) -> bool {
        self.text == other.text && self.same_turn(other)
    }
    fn same_turn(&self, other: &Self) -> bool {
        (self.speaker == other.speaker || (self.owner && other.owner))
            && match (self.source_ms, other.source_ms) {
                (Some(mine), Some(theirs)) => mine == theirs,
                _ => self.start == other.start,
            }
            && match (&self.conversation, &other.conversation) {
                (Some(mine), Some(theirs)) => mine == theirs,
                _ => true,
            }
    }
}

/// What a conversation segment holds once an export reaches it: the export's
/// messages, and each one already there that the export lacks. An export can
/// lack a conversation deleted since, and an older one can arrive last. Where
/// two give one moment different words, nothing says which came later: both stay.
pub(crate) fn with_messages_already_there(
    present: &str,
    arriving: &str,
    previous: Option<&BTreeMap<usize, String>>,
) -> String {
    let mut all: Vec<_> = arriving.lines().filter_map(Message::read).collect();
    let mut matched = vec![false; all.len()];
    let mut missing = Vec::new();
    // A damaged line stays as it is, at the end. The first line is the header.
    let mut damaged = Vec::new();
    for line in present.lines().skip(1) {
        let Some(message) = Message::read(line) else {
            damaged.push(line);
            continue;
        };
        match (0..matched.len()).find(|&at| !matched[at] && all[at].is(&message)) {
            Some(at) => matched[at] = true,
            None => missing.push(message),
        }
    }
    // Reserve exact matches first, including repeated and edited replies.
    if let Some(previous) = previous {
        missing.retain(|message| {
            if let Some(at) = (0..matched.len()).find(|&at| {
                !matched[at]
                    && previous.get(&at) == Some(&message.text)
                    && all[at].same_turn(message)
            }) {
                matched[at] = true;
                false
            } else {
                true
            }
        });
    }
    if missing.is_empty() && damaged.is_empty() {
        return arriving.to_owned();
    }
    all.extend(missing);
    all.sort_by(|a, b| (&a.start, a.source_ms).cmp(&(&b.start, b.source_ms)));

    let mut contents = String::new();
    if let Some(Ok(mut header)) = arriving.lines().next().map(serde_json::from_str::<Value>) {
        let sent = || all.iter().filter_map(|message| message.sent_at);
        if let Some(header) = header.as_object_mut() {
            let one_moment = all.iter().all(|message| {
                message.source_ms == all[0].source_ms && message.conversation == all[0].conversation
            });
            if sent().next().is_some() || !one_moment {
                header.remove("shared_at");
            }
            if let (Some(first), Some(last)) = (sent().min(), sent().max()) {
                header.insert("first_sent_at".into(), json!(first.to_string()));
                header.insert("last_sent_at".into(), json!(last.to_string()));
            }
        }
        contents.push_str(&header.to_string());
        contents.push('\n');
    }
    for line in all.iter().map(|message| message.line).chain(damaged) {
        contents.push_str(line);
        contents.push('\n');
    }
    contents
}

#[derive(Default)]
struct Thread {
    date: String,
    messages: u64,
    preview: Option<String>,
    segments: Vec<(String, String)>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::write_rendered;
    use crate::shared::{PlannedEntry, PlannedSegment, PlannedThread};

    /// One export's window: each message's second, speaker and words.
    fn export(id: &str, messages: &[(i8, &str, &str)]) -> RenderedImport {
        let entries = messages
            .iter()
            .map(|(second, speaker, text)| {
                let at: jiff::Timestamp = format!("2024-01-01T10:00:{second:02}Z").parse().unwrap();
                PlannedEntry {
                    sent_at: Some(at),
                    start: format!("00:00:{second:02}"),
                    speaker: (*speaker).to_owned(),
                    text: (*text).to_owned(),
                    thread: 0,
                    source_ms: at.as_millisecond(),
                }
            })
            .collect();
        let plan = ImportPlan {
            segments: vec![PlannedSegment {
                day: "20240101".to_owned(),
                segment_key: "100000_300".to_owned(),
                model_slug: None,
                entries,
            }],
            affected_days: vec!["20240101".to_owned()],
            item_count: messages.len() as u64,
            date_range: ("20240101".to_owned(), "20240101".to_owned()),
            skipped: Vec::new(),
            threads: vec![PlannedThread {
                title: "Creek".to_owned(),
                title_fallback: None,
                id: Some("conv-0".to_owned()),
                url: None,
            }],
        };
        render(RegistrySource::Chatgpt, plan, id)
    }

    fn save(root: &std::path::Path, export: &RenderedImport) -> (Value, Vec<String>) {
        let outcome = write_rendered(root, Some("20260101_000000"), export);
        assert!(outcome.error.is_none());
        let text = std::fs::read_to_string(
            root.join("chronicle/20240101/import.chatgpt/100000_300")
                .join(TRANSCRIPT_FILE),
        )
        .unwrap();
        let mut lines = text
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap());
        let header = lines.next().unwrap();
        let words = lines.map(|row| row["text"].as_str().unwrap().to_owned());
        (header, words.collect())
    }

    #[test]
    fn a_later_export_keeps_what_an_earlier_one_brought() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let first = export(
            "a",
            &[
                (0, "Human", "where is the creek"),
                (10, "Assistant", "north"),
                (20, "Human", "ok"),
                (20, "Human", "ok"),
            ],
        );
        let (_, words) = save(root, &first);
        assert_eq!(words, ["where is the creek", "north", "ok", "ok"]);
        assert_eq!(save(root, &first).1, words, "a repeat adds nothing");

        // One answer reads differently, one message is new, two are missing.
        let second = export(
            "b",
            &[
                (0, "Human", "where is the creek"),
                (10, "Assistant", "north, past the mill"),
                (30, "Human", "thanks"),
            ],
        );
        let both = [
            "where is the creek",
            "north, past the mill",
            "north",
            "ok",
            "ok",
            "thanks",
        ];
        let (header, words) = save(root, &second);
        assert_eq!(words, both);
        assert_eq!(header["imported"]["id"], "b");
        assert_eq!(header["first_sent_at"], "2024-01-01T10:00:00Z");
        assert_eq!(header["last_sent_at"], "2024-01-01T10:00:30Z");

        // Either file again, in either order, adds nothing.
        for (again, last) in [(&second, "10:00:30Z"), (&first, "10:00:30Z")] {
            let (header, mut words) = save(root, again);
            assert!(header["last_sent_at"].as_str().unwrap().ends_with(last));
            let mut both = both.map(str::to_owned).to_vec();
            words.sort();
            both.sort();
            assert_eq!(words, both);
        }
    }

    #[test]
    fn a_conversation_that_cannot_be_read_is_left_alone() {
        let root = tempfile::tempdir().unwrap();
        let arriving = export("a", &[(0, "Human", "where is the creek")]);
        save(root.path(), &arriving);
        let kept = root
            .path()
            .join("chronicle/20240101/import.chatgpt/100000_300")
            .join(TRANSCRIPT_FILE);
        std::fs::write(&kept, b"{}\n\xff\n").unwrap();
        let outcome = write_rendered(root.path(), Some("20260101_000000"), &arriving);
        assert!(outcome.error.is_some());
        assert_eq!(std::fs::read(&kept).unwrap(), b"{}\n\xff\n");
    }

    #[test]
    fn a_message_kept_before_instants_were_is_the_same_message() {
        let arriving = &export("b", &[(0, "Human", "hello")]).files[0].contents;
        let present = "{\"imported\":{\"id\":\"a\"}}\n\
            {\"start\":\"00:00:00\",\"speaker\":\"Human\",\"text\":\"hello\"}\n";
        assert_eq!(
            &with_messages_already_there(present, arriving, None),
            arriving
        );

        // A line that can't be read isn't dropped, and isn't added twice.
        let damaged = format!("{present}{{\"start\":\"00:0\n");
        let once = with_messages_already_there(&damaged, arriving, None);
        assert_eq!(once, format!("{arriving}{{\"start\":\"00:0\n"));
        assert_eq!(with_messages_already_there(&once, arriving, None), once);
    }
}
