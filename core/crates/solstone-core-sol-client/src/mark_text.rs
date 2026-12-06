// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Formatting helpers for journal marks using external `spl_core` mark types.
//! Punctuation here must match `solstone_core_sol_link::mark` (`spoken_mark` and `mark_words`).

use serde_json::Value;
use spl_core::mark::{MarkError, MarkRenderSpec};

/// Said wherever the journal's mark exists but can't be read or worked out.
#[cfg(test)]
pub(crate) const MARK_UNAVAILABLE_LINE: &str = "your journal's mark: unavailable right now";
#[cfg(test)]
pub(crate) const NO_IDENTITY_YET_LINE: &str =
    "your journal's identity is created when its mark is locked in during setup.";

#[cfg(not(test))]
pub use spl_core::mark::mark_from_jid;

/// Test builds memoize successful derivations: each one is a deliberately
/// slow Argon2id pass, and the tests reuse a handful of journal IDs.
#[cfg(test)]
pub fn mark_from_jid(jid: &str) -> Result<spl_core::mark::Mark, MarkError> {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};

    static MARKS: LazyLock<Mutex<HashMap<String, spl_core::mark::Mark>>> =
        LazyLock::new(Default::default);
    if let Some(mark) = MARKS.lock().expect("mark memo").get(jid) {
        return Ok(mark.clone());
    }
    let mark = spl_core::mark::mark_from_jid(jid)?;
    MARKS
        .lock()
        .expect("mark memo")
        .insert(jid.to_owned(), mark.clone());
    Ok(mark)
}

fn format_spoken_mark(color1: &str, color2: &str, word1: &str, word2: &str) -> String {
    format!("{color1}, {color2} · {word1}·{word2}")
}

/// Canonical spoken mark: `{color1}, {color2} · {word1}·{word2}`.
#[must_use]
pub fn spoken_mark(spec: &MarkRenderSpec) -> String {
    format_spoken_mark(
        &spec.icon1.color.name,
        &spec.icon2.color.name,
        &spec.words[0],
        &spec.words[1],
    )
}

/// Format a JSON `MarkRenderSpec` payload in canonical spoken mark order.
///
/// Returns `None` if the value is missing required fields or contains blank color/word labels.
#[must_use]
pub fn spoken_mark_from_render_value(value: &Value) -> Option<String> {
    let color1 = value.pointer("/icon1/color/name")?.as_str()?.trim();
    let color2 = value.pointer("/icon2/color/name")?.as_str()?.trim();
    let words = value.get("words")?.as_array()?;
    if words.len() != 2 {
        return None;
    }
    let word1 = words[0].as_str()?.trim();
    let word2 = words[1].as_str()?.trim();
    if color1.is_empty() || color2.is_empty() || word1.is_empty() || word2.is_empty() {
        return None;
    }
    Some(format_spoken_mark(color1, color2, word1, word2))
}

pub fn mark_words_from_jid(jid: &str) -> Result<String, MarkError> {
    let mark = mark_from_jid(jid)?;
    let spec = mark.to_render_spec();
    Ok(format!("{}·{}", spec.words[0], spec.words[1]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn spoken_mark_from_render_value_formats_valid_spec_and_rejects_incomplete() {
        let jid = "01234567-89ab-8cde-8f01-23456789abcd";
        let spec = mark_from_jid(jid).expect("mark").to_render_spec();
        let expected = spoken_mark(&spec);
        let value = serde_json::to_value(&spec).expect("serialize");
        assert_eq!(spoken_mark_from_render_value(&value), Some(expected));

        let mut blank_color = value.clone();
        blank_color["icon1"]["color"]["name"] = json!("   ");
        assert_eq!(spoken_mark_from_render_value(&blank_color), None);

        let mut blank_word = value;
        blank_word["words"][1] = json!("");
        assert_eq!(spoken_mark_from_render_value(&blank_word), None);

        assert_eq!(spoken_mark_from_render_value(&json!(null)), None);
        assert_eq!(spoken_mark_from_render_value(&json!({})), None);
    }
}
