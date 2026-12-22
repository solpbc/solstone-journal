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

#[derive(Default)]
struct Thread {
    date: String,
    messages: u64,
    preview: Option<String>,
    segments: Vec<(String, String)>,
}
