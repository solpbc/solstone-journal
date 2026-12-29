// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A smaller text for a window too small for a segment source: it reaches the
//! model through `overflow_text`, so a larger window still reads the source
//! whole (docs/GENERATE.md § `overflow_text`).

use serde_json::{Map, Value, json};

/// Room for the request's message framing and tokenizer boundary effects
/// between separately counted parts.
const FRAMING_TOKENS: u32 = 256;

#[derive(Clone, Debug)]
pub(crate) struct FloorReading {
    pub(crate) text: String,
    pub(crate) pages_not_whole: usize,
    pub(crate) chars_left_out: usize,
}

/// Prepared floor reading paired with its content-free run-log event.
#[derive(Clone, Debug, Default)]
pub(crate) struct FloorReadingOutcome {
    pub(crate) reading: Option<FloorReading>,
    pub(crate) event: Option<Value>,
}

impl FloorReadingOutcome {
    pub(crate) fn none() -> Self {
        Self::default()
    }

    pub(crate) fn event_only(event: Value) -> Self {
        Self {
            reading: None,
            event: Some(event),
        }
    }

    pub(crate) fn built(reading: FloorReading, event: Value) -> Self {
        Self {
            reading: Some(reading),
            event: Some(event),
        }
    }
}

pub(crate) fn browser_built_event(
    talent: &str,
    raw_tokens: u32,
    budget_tokens: u32,
    files: usize,
    reading_tokens: u32,
    reading: &FloorReading,
) -> Value {
    json!({
        "event": "floor_reading",
        "kind": "browser",
        "talent": talent,
        "built": true,
        "reason": "built",
        "raw_tokens": raw_tokens,
        "budget_tokens": budget_tokens,
        "files": files,
        "reading_tokens": reading_tokens,
        "lines_left_out": reading.pages_not_whole,
        "chars_left_out": reading.chars_left_out,
        "partial": reading.pages_not_whole > 0,
    })
}

pub(crate) fn browser_not_built_event(
    talent: &str,
    reason: &'static str,
    raw_tokens: u32,
    budget_tokens: u32,
    files: usize,
    match_count: Option<usize>,
) -> Value {
    let mut event = json!({
        "event": "floor_reading",
        "kind": "browser",
        "talent": talent,
        "built": false,
        "reason": reason,
        "raw_tokens": raw_tokens,
        "budget_tokens": budget_tokens,
        "files": files,
    });
    if let Some(count) = match_count {
        event["match_count"] = json!(count);
    }
    event
}

pub(crate) fn document_built_event(
    talent: &str,
    raw_tokens: u32,
    budget_tokens: u32,
    files: usize,
    pages: usize,
    reading_tokens: u32,
    reading: &FloorReading,
) -> Value {
    json!({
        "event": "floor_reading",
        "kind": "document",
        "talent": talent,
        "built": true,
        "reason": "built",
        "raw_tokens": raw_tokens,
        "budget_tokens": budget_tokens,
        "files": files,
        "pages": pages,
        "reading_tokens": reading_tokens,
        "pages_not_whole": reading.pages_not_whole,
        "chars_left_out": reading.chars_left_out,
        "partial": reading.pages_not_whole > 0,
    })
}

pub(crate) fn document_not_built_event(
    talent: &str,
    reason: &'static str,
    raw_tokens: u32,
    budget_tokens: u32,
    files: usize,
    pages: usize,
) -> Value {
    json!({
        "event": "floor_reading",
        "kind": "document",
        "talent": talent,
        "built": false,
        "reason": reason,
        "raw_tokens": raw_tokens,
        "budget_tokens": budget_tokens,
        "files": files,
        "pages": pages,
    })
}

impl FloorReading {
    /// What a result read from this text records as left out, if it left anything out.
    pub(crate) fn input_budget(&self) -> Option<Value> {
        (self.pages_not_whole > 0).then(|| {
            json!({
                "clipped": true,
                "used_overflow_text": true,
                "dropped_entries": self.pages_not_whole,
                "dropped_chars": self.chars_left_out,
            })
        })
    }
}

/// The first text part's room at the floor window. The Generate boundary takes
/// an overflow text only when it fits with the full reply, which can be larger
/// than the input budget's capped reservation.
pub(crate) fn floor_budget(config: &Map<String, Value>) -> Option<u32> {
    let max_output_tokens = config
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|tokens| u32::try_from(tokens).ok())?;
    let preserved: u32 = ["user_instruction", "prompt"]
        .iter()
        .filter_map(|key| config.get(*key).and_then(Value::as_str))
        .map(solstone_core_tokens::count)
        .sum();
    Some(
        solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS
            .saturating_sub(max_output_tokens)
            .saturating_sub(preserved + 2 * FRAMING_TOKENS),
    )
}

/// One cap across the files' needs: each gets what it needs, up to the largest cap the room allows.
pub(crate) fn shares_of(needs: &[u32], room: u32) -> Vec<u32> {
    let total = |cap: u32| -> u64 {
        needs
            .iter()
            .map(|need| u64::from((*need).min(cap)))
            .sum::<u64>()
    };
    let (mut low, mut high) = (0, needs.iter().copied().max().unwrap_or(0));
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        if total(middle) <= u64::from(room) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    needs.iter().map(|need| (*need).min(low)).collect()
}
