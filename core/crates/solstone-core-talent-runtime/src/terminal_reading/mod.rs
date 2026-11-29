// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Terminal-only segments, sampled to fit the floor window for the talents that
//! read them, Sense and Screen (docs/THINK.md § Terminal segments).
//!
//! Each tmux session's captures become entries: each pane's screen when first
//! seen, the lines that later appeared on it, each line once and none the pane
//! already showed in the stream's segment before, and the input the owner
//! typed. The entries are then fitted to the budget the floor window
//! leaves after everything else in the request, so the source is bounded by
//! design and reads the same on every backend. The result takes the place of
//! the screen captures in the talent's ordinary request, which runs, validates and
//! publishes like any other.
mod cursor;
mod diff_matcher;
#[cfg(all(test, feature = "full-tests"))]
mod preparation_tests;
mod sample;
mod screen;

use crate::{ExecutionContext, PreparedTalent};
use serde_json::{Value, json};
use solstone_core_format::segment::segment_key;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Typed input kept per segment, newest first.
const TYPED_BUDGET_BYTES: usize = 6000;
/// Room for the request's message framing and tokenizer boundary effects
/// between separately counted parts.
const FRAMING_TOKENS: u32 = 256;
/// Largest capture file read from the segment before; a larger one is skipped.
const MAX_BEFORE_BYTES: u64 = 32 * 1024 * 1024;
/// Distinct terminal contexts listed, the most observed first.
const CONTEXT_ROWS: usize = 30;
/// Desktop-activity fields that locate a record rather than describe it.
const CONTEXT_PLUMBING: [&str; 9] = [
    "v", "t", "method", "ts", "end_ts", "start_ms", "end_ms", "stream", "path",
];

/// Sense instruction injected only when a terminal segment actually contains
/// an owner-listed `output_sessions` workspace (`#424`). Keeping it out of
/// ordinary attached sessions prevents small models from inventing
/// "the agent in <window>" or "the agent in <session>" on unlisted workspaces.
const LISTED_TERMINAL_SENSE_RULE: &str = "\n\n## Listed agent terminal sessions\n\
- A terminal workspace under the line \"Nobody was at the keyboard\" is not the owner: its `activity_summary` and `facets[].activity` open with \"The agent in\" and the session name that line gives (written without quotes and never a window's name), then the past-tense verb.\n\
- A terminal workspace under the line \"The owner typed requests to the agent\" holds both: open with what the owner typed (\"Asked the agent in <session> to …\"), and include in the same sentence what the agent then did using \"the agent in <session>\" as its subject (for example, \"Asked the agent in qa to run the tests; the agent in qa ran them and reported all passed.\").";

/// The capture's desktop activity, each distinct context once: what the
/// terminal reported about the focused pane (its title, working directory,
/// program, window), in order of first appearance, with how often it was seen.
/// Unlisted session names are omitted so internal/ephemeral multiplexer labels
/// are not read as apps or projects; listed sessions keep their label.
fn desktop_context(
    records: &[serde_json::Map<String, Value>],
    listed_sessions: &HashSet<&str>,
) -> String {
    let mut rows: Vec<(String, usize)> = Vec::new();
    for record in records {
        let show_session = record
            .get("session")
            .and_then(Value::as_str)
            .is_some_and(|s| listed_sessions.contains(s));
        let mut fields: Vec<(&String, &Value)> = record
            .iter()
            .filter(|(key, value)| {
                !CONTEXT_PLUMBING.contains(&key.as_str())
                    && !value.is_null()
                    && (key.as_str() != "session" || show_session)
            })
            .collect();
        fields.sort_by_key(|(key, _)| (key.as_str() != "kind", key.as_str()));
        let row = fields
            .iter()
            .map(|(key, value)| match value {
                Value::String(text) => format!(
                    "{key} \"{}\"",
                    solstone_core_format::content::screen_text::redact_inline(text)
                ),
                other => format!("{key} {other}"),
            })
            .collect::<Vec<_>>()
            .join(" · ");
        match rows.iter_mut().find(|(known, _)| *known == row) {
            Some((_, seen)) => *seen += 1,
            None => rows.push((row, 1)),
        }
    }
    let mut kept: Vec<usize> = (0..rows.len()).collect();
    kept.sort_by_key(|&i| (std::cmp::Reverse(rows[i].1), i));
    kept.truncate(CONTEXT_ROWS);
    kept.sort_unstable();
    let mut text = format!(
        "Terminal focus reported with the capture, each distinct context once, in order of first appearance ({} observations):\n",
        records.len()
    );
    for i in &kept {
        let (row, seen) = &rows[*i];
        text.push_str(&format!("- {row} ({seen}×)\n"));
    }
    if rows.len() > kept.len() {
        text.push_str(&format!(
            "[{} less frequent contexts left out]\n",
            rows.len() - kept.len()
        ));
    }
    text
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    /// Lets a test see the request as preparation built it before sampling.
    static SKIP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `HH:MM:SS` for a capture `offset` seconds after the segment start.
pub(super) fn clock(base_ms: i64, offset: f64) -> String {
    let value = (base_ms + (offset * 1000.0).round() as i64).rem_euclid(86_400_000);
    format!(
        "{:02}:{:02}:{:02}",
        value / 3_600_000,
        (value / 60_000) % 60,
        (value / 1_000) % 60
    )
}

/// Replace a terminal-only segment's screen captures with their sampled
/// reading, and return what was read and left out. Any other segment, or one
/// whose sources cannot be bound to the bytes that were rendered, keeps the
/// ordinary request.
pub(crate) fn prepare(prepared: &mut PreparedTalent, context: &ExecutionContext) -> Option<Value> {
    #[cfg(all(test, feature = "full-tests"))]
    if SKIP.with(std::cell::Cell::get) {
        return None;
    }
    if !matches!(prepared.name.as_str(), "sense" | "screen")
        || prepared.config.contains_key("messages")
        || prepared.config.contains_key("hook")
        || prepared.config.contains_key("span")
        || prepared.config.contains_key("activity")
    {
        return None;
    }
    let counts = prepared.config.get("source_counts")?;
    if counts["transcripts"] != 0
        || counts["talents"] != 0
        || counts["percepts"].as_u64()? == 0
        || prepared.config.get("_memory_sources")? != &json!([])
    {
        return None;
    }
    let sources = prepared
        .entry_sources
        .iter()
        .map(Option::as_ref)
        .collect::<Option<Vec<_>>>()?;
    if sources.len() != counts["percepts"].as_u64()? as usize {
        return None;
    }
    let transcript = prepared.config.get("transcript")?.as_str()?.to_owned();
    let base_ms = base_ms(prepared)?;
    let day = prepared.config.get("day")?.as_str()?;
    let segment = prepared.config.get("segment")?.as_str()?;
    let stream = prepared.config.get("stream").and_then(Value::as_str);
    // Every source is checked below to sit in this segment's directory.
    let segment_dir = sources.first()?.path.parent()?.to_path_buf();
    let mut screens: Vec<(String, String, Vec<Value>)> = Vec::new();
    let mut contexts: Vec<(String, &[serde_json::Map<String, Value>])> = Vec::new();
    for source in sources {
        let mut expected = context.journal.join("chronicle").join(day);
        if let Some(stream) = &source.stream {
            expected = expected.join(stream);
        }
        expected = expected.join(segment).join(&source.file);
        if source.path != expected
            || source.path.file_name()?.to_str()? != source.file
            || source.unparsed_lines != 0
            || stream.is_some_and(|stream| source.stream.as_deref() != Some(stream))
        {
            return None;
        }
        if source.file.ends_with("_desktop_activity.jsonl")
            && !source.records.is_empty()
            && source.records.iter().all(|record| {
                record.get("v").and_then(Value::as_u64) == Some(1)
                    && record.get("t").and_then(Value::as_str) == Some("desktop_activity")
                    && record.get("method").and_then(Value::as_str) == Some("tmux")
                    && matches!(
                        record.get("kind").and_then(Value::as_str),
                        Some("terminal" | "availability")
                    )
            })
        {
            let rendered = source
                .chunks
                .iter()
                .map(|(chunk, _)| chunk.as_str())
                .collect::<Vec<_>>()
                .join("\n\n");
            let rendered = rendered.trim();
            if rendered.is_empty() || transcript.matches(rendered).count() != 1 {
                return None;
            }
            contexts.push((rendered.to_owned(), &source.records));
            continue;
        }
        let mut frames: Vec<Value> = source
            .records
            .iter()
            .filter(|r| r.contains_key("timestamp"))
            .cloned()
            .map(Value::Object)
            .collect();
        if frames.is_empty()
            || frames.len() != source.chunks.len()
            || frames.iter().any(|f| !valid_frame(f))
            || frames
                .iter()
                .zip(&source.chunks)
                .any(|(f, (_, r))| f.as_object() != Some(r))
        {
            return None;
        }
        let rendered = source
            .chunks
            .iter()
            .map(|(s, _)| s.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if rendered.is_empty() || transcript.matches(&rendered).count() != 1 {
            return None;
        }
        frames.sort_by(|a, b| {
            a["timestamp"]
                .as_f64()
                .unwrap_or(0.0)
                .total_cmp(&b["timestamp"].as_f64().unwrap_or(0.0))
        });
        let name = frames[0]["content"]["tmux"]["session"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        screens.push((rendered, name, frames));
    }
    if screens.is_empty() {
        return None;
    }
    // Everything but the screen captures is read whole; the captures get the rest.
    let max_output_tokens = prepared
        .config
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|tokens| u32::try_from(tokens).ok())?;
    let floor = solstone_core_local::generate::compute_input_budget(
        max_output_tokens,
        solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
    );
    let typed_budget = TYPED_BUDGET_BYTES / screens.len();
    let before_all_panes = merge_shown(&shown_before(&segment_dir, segment));
    let sessions: Vec<screen::Session> = screens
        .iter()
        .map(|(_, name, frames)| screen::read(name, frames, typed_budget, &before_all_panes))
        .collect();
    let any_listed = sessions.iter().any(|s| s.listed);
    let listed_sessions: HashSet<&str> = sessions
        .iter()
        .filter(|s| s.listed)
        .map(|s| s.name.as_str())
        .collect();
    let rendered_contexts: Vec<(String, String)> = contexts
        .into_iter()
        .map(|(rendered, records)| (rendered, desktop_context(records, &listed_sessions)))
        .collect();
    let mut transcript = transcript;
    for (rendered, context) in &rendered_contexts {
        transcript = transcript.replacen(rendered, context.trim_end(), 1);
    }
    let mut rest = transcript.clone();
    for (rendered, _, _) in &screens {
        rest = rest.replacen(rendered, "", 1);
    }
    let mut instruction = prepared
        .config
        .get("user_instruction")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if prepared.name == "sense" && any_listed {
        instruction.push_str(LISTED_TERMINAL_SENSE_RULE);
    }
    let fixed = solstone_core_tokens::count(&rest)
        + solstone_core_tokens::count(&instruction)
        + FRAMING_TOKENS;
    let budget = floor.checked_sub(fixed)?;
    let fit = sample::fit(&sessions, base_ms, budget, &|text| {
        solstone_core_tokens::count(text)
    });
    let mut text = transcript;
    for ((rendered, _, _), reading) in screens.iter().zip(&fit.texts) {
        text = text.replacen(rendered, reading.trim_end(), 1);
    }
    prepared
        .config
        .insert("transcript".to_owned(), Value::String(text));
    if prepared.name == "sense" && any_listed {
        prepared
            .config
            .insert("user_instruction".to_owned(), Value::String(instruction));
    }
    // Spelling views bind speech; a terminal-only segment has none.
    prepared.config.remove(crate::product_names::VIEW_KEY);
    // The reading fits one request, so Screen no longer splits the segment.
    prepared.config.remove("_screen_batch_cuts");
    Some(json!({
        "event": "terminal_reading",
        "talent": prepared.name,
        "branch": "sampled",
        "sessions": sessions.len(),
        "contexts": rendered_contexts.len(),
        "captures": sessions.iter().map(|s| s.captures).sum::<usize>(),
        "typed": sessions.iter().flat_map(|s| &s.items).filter(|i| i.kind == screen::Kind::Typed).count(),
        "typed_left_out": sessions.iter().map(|s| s.typed_left_out).sum::<usize>(),
        "entries": fit.entries,
        "entries_left_out": fit.entries_left_out,
        "lines": fit.lines,
        "lines_shown": fit.lines_shown,
        "line_cap": fit.line_cap,
        "tokens": fit.tokens,
        "budget": budget,
    }))
}

/// Replace raw tmux screen captures and tmux desktop-activity blocks inside
/// `transcript` for one segment's `sources` (used by Work under-floor and Story
/// raw-percept fallback when `screen.json` is unavailable).
pub(crate) fn replace_segment_sources(
    transcript: &mut String,
    sources: &[Option<solstone_core_transcripts::EntrySource>],
    segment_dir: &Path,
    segment: &str,
    budget: u32,
) -> bool {
    let Some(base_ms) = base_ms_from_segment(segment) else {
        return false;
    };
    let mut screens: Vec<(String, String, Vec<Value>)> = Vec::new();
    let mut contexts: Vec<(String, &[serde_json::Map<String, Value>])> = Vec::new();
    for source in sources.iter().flatten() {
        if source.path.parent() != Some(segment_dir) || source.unparsed_lines != 0 {
            continue;
        }
        if source.file.ends_with("_desktop_activity.jsonl")
            && !source.records.is_empty()
            && source.records.iter().all(|record| {
                record.get("v").and_then(Value::as_u64) == Some(1)
                    && record.get("t").and_then(Value::as_str) == Some("desktop_activity")
                    && record.get("method").and_then(Value::as_str) == Some("tmux")
                    && matches!(
                        record.get("kind").and_then(Value::as_str),
                        Some("terminal" | "availability")
                    )
            })
        {
            let rendered = source
                .chunks
                .iter()
                .map(|(chunk, _)| chunk.as_str())
                .collect::<Vec<_>>()
                .join("\n\n");
            let rendered = rendered.trim();
            if !rendered.is_empty() && transcript.matches(rendered).count() == 1 {
                contexts.push((rendered.to_owned(), &source.records));
            }
            continue;
        }
        let mut frames: Vec<Value> = source
            .records
            .iter()
            .filter(|r| r.contains_key("timestamp"))
            .cloned()
            .map(Value::Object)
            .collect();
        if frames.is_empty()
            || frames.len() != source.chunks.len()
            || frames.iter().any(|f| !valid_frame(f))
            || frames
                .iter()
                .zip(&source.chunks)
                .any(|(f, (_, r))| f.as_object() != Some(r))
        {
            continue;
        }
        let rendered = source
            .chunks
            .iter()
            .map(|(s, _)| s.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if rendered.is_empty() || transcript.matches(&rendered).count() != 1 {
            continue;
        }
        frames.sort_by(|a, b| {
            a["timestamp"]
                .as_f64()
                .unwrap_or(0.0)
                .total_cmp(&b["timestamp"].as_f64().unwrap_or(0.0))
        });
        let name = frames[0]["content"]["tmux"]["session"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        screens.push((rendered, name, frames));
    }
    if screens.is_empty() {
        return false;
    }
    let typed_budget = TYPED_BUDGET_BYTES / screens.len();
    let before_all_panes = merge_shown(&shown_before(segment_dir, segment));
    let sessions: Vec<screen::Session> = screens
        .iter()
        .map(|(_, name, frames)| screen::read(name, frames, typed_budget, &before_all_panes))
        .collect();
    let listed_sessions: HashSet<&str> = sessions
        .iter()
        .filter(|s| s.listed)
        .map(|s| s.name.as_str())
        .collect();
    for (rendered, records) in contexts {
        let context = desktop_context(records, &listed_sessions);
        *transcript = transcript.replacen(&rendered, context.trim_end(), 1);
    }
    let fit = sample::fit(&sessions, base_ms, budget, &|text| {
        solstone_core_tokens::count(text)
    });
    for ((rendered, _, _), reading) in screens.iter().zip(&fit.texts) {
        *transcript = transcript.replacen(rendered, reading.trim_end(), 1);
    }
    true
}

/// Apply sampled terminal readings to under-floor Work requests that still hold
/// raw tmux screen and desktop-activity blocks (terminal-only, no speech
/// transcripts whose byte offsets could shift).
pub(crate) fn prepare_for_work(prepared: &mut PreparedTalent) -> bool {
    if prepared.name != "work"
        || prepared.story_input_fitted
        || crate::story_input::over_floor(&prepared.config)
        || prepared.entry_sources.is_empty()
        || prepared.config.contains_key("messages")
        || prepared
            .config
            .get("source_counts")
            .and_then(|counts| counts.get("transcripts"))
            .and_then(Value::as_u64)
            != Some(0)
    {
        return false;
    }
    let Some(mut transcript) = prepared
        .config
        .get("transcript")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return false;
    };
    let mut by_segment: BTreeMap<String, PathBuf> = BTreeMap::new();
    for source in prepared.entry_sources.iter().flatten() {
        let Some(dir) = source.path.parent() else {
            continue;
        };
        let Some(seg) = dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if segment_key(seg).as_deref() == Some(seg) {
            by_segment
                .entry(seg.to_owned())
                .or_insert_with(|| dir.to_path_buf());
        }
    }
    if by_segment.is_empty() {
        return false;
    }
    let total_budget = crate::story_input::floor_budget(&prepared.config).unwrap_or(16_384);
    let per_segment = (total_budget / (by_segment.len() as u32).max(1)).max(1024);
    let mut replaced = false;
    for (seg, dir) in &by_segment {
        if replace_segment_sources(
            &mut transcript,
            &prepared.entry_sources,
            dir,
            seg,
            per_segment,
        ) {
            replaced = true;
        }
    }
    if replaced {
        prepared
            .config
            .insert("transcript".to_owned(), Value::String(transcript));
        prepared.config.remove(crate::product_names::VIEW_KEY);
    }
    replaced
}

/// Lines one tmux pane showed at one capture, each at its first appearance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownLines {
    /// Milliseconds from the segment start.
    pub offset_ms: i64,
    /// Distinguishes panes (and sessions) within a segment, for grouping.
    pub pane: usize,
    pub lines: Vec<String>,
}

/// What a segment's tmux captures showed, for the screen-text record: each
/// pane's screen when first seen, then only lines that later appeared on it,
/// each once, in time order. The same reading Sense and Screen follow, without
/// the separate typed-input entries: what was typed is here only as the pane
/// echoed it, which is what was visible. Nor does it read the segment before:
/// a line that comes back into view was visible again. `None` when any frame is not a
/// canonical tmux capture.
#[must_use]
pub fn terminal_shown_lines(frames: &[Value]) -> Option<Vec<ShownLines>> {
    if frames.iter().any(|frame| !valid_frame(frame)) {
        return None;
    }
    let mut frames = frames.to_vec();
    frames.sort_by(|a, b| {
        a["timestamp"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(&b["timestamp"].as_f64().unwrap_or(0.0))
    });
    let mut sessions: Vec<(String, Vec<Value>)> = Vec::new();
    for frame in frames {
        let name = frame["content"]["tmux"]["session"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        match sessions.iter_mut().find(|(known, _)| *known == name) {
            Some((_, list)) => list.push(frame),
            None => sessions.push((name, vec![frame])),
        }
    }
    let mut shown = Vec::new();
    let mut pane_base = 0;
    for (name, frames) in &sessions {
        let session = screen::read(name, frames, 0, &screen::Shown::new());
        for item in session.items {
            if item.kind == screen::Kind::Typed {
                continue;
            }
            shown.push(ShownLines {
                offset_ms: (item.time * 1000.0).round() as i64,
                pane: pane_base + item.pane,
                lines: item.lines,
            });
        }
        pane_base += session.panes.len();
    }
    shown.sort_by_key(|item| item.offset_ms);
    Some(shown)
}

/// What each tmux pane showed in the stream's segment before this one, by
/// session name: the latest earlier segment beside this one. Its frames only
/// say what was already shown, so a line coming back into view later is not
/// read as new. Empty when there is none, or for a capture that cannot be read.
fn shown_before(segment_dir: &Path, segment: &str) -> HashMap<String, screen::Shown> {
    let Some(stream_dir) = segment_dir.parent() else {
        return HashMap::new();
    };
    let Some(before) = fs::read_dir(stream_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            segment_key(name).as_deref() == Some(name.as_str()) && name.as_str() < segment
        })
        .max()
    else {
        return HashMap::new();
    };
    let mut frames = Vec::new();
    for entry in fs::read_dir(stream_dir.join(before))
        .into_iter()
        .flatten()
        .flatten()
    {
        let file = entry.file_name();
        let Some(file) = file.to_str() else {
            continue;
        };
        if !(file == "screen.jsonl" || file.ends_with("_screen.jsonl"))
            || !entry
                .metadata()
                .is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_BEFORE_BYTES)
        {
            continue;
        }
        let Ok(text) = fs::read_to_string(entry.path()) else {
            continue;
        };
        frames.extend(
            text.lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter(valid_frame),
        );
    }
    screen::shown_by_pane(&frames)
}

/// Fallback lookup across tmux session aliases on the same server (e.g., an
/// ephemeral grouped client session reconnecting under a new suffix) keyed by
/// server-global pane id (`%N`).
fn merge_shown(by_session: &HashMap<String, screen::Shown>) -> screen::Shown {
    let mut merged = screen::Shown::new();
    for panes in by_session.values() {
        for (pane_id, lines) in panes {
            merged
                .entry(pane_id.clone())
                .or_default()
                .extend(lines.iter().cloned());
        }
    }
    merged
}

fn valid_frame(frame: &Value) -> bool {
    let tmux = &frame["content"]["tmux"];
    frame["timestamp"].as_f64().is_some_and(f64::is_finite)
        && tmux.is_object()
        && tmux["session"].as_str().is_some_and(|s| !s.is_empty())
        && tmux["window"]["id"].as_str().is_some_and(|s| !s.is_empty())
        && tmux["panes"].as_array().is_some_and(|ps| {
            !ps.is_empty()
                && ps.iter().all(|p| {
                    p["id"].as_str().is_some_and(|s| !s.is_empty()) && p["content"].is_string()
                })
        })
}

fn base_ms(prepared: &PreparedTalent) -> Option<i64> {
    let segment = prepared.config.get("segment")?.as_str()?;
    base_ms_from_segment(segment)
}

fn base_ms_from_segment(segment: &str) -> Option<i64> {
    let clock = segment.split('_').next()?;
    if clock.len() != 6 || !clock.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let h: i64 = clock[..2].parse().ok()?;
    let m: i64 = clock[2..4].parse().ok()?;
    let s: i64 = clock[4..].parse().ok()?;
    if h >= 24 || m >= 60 || s >= 60 {
        return None;
    }
    Some((h * 3600 + m * 60 + s) * 1000)
}
