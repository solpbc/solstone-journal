// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Keeps the start and end of an answer the model never finished.
//!
//! An incomplete JSON answer is refused with only a reason code, and a text
//! answer cut at its ceiling is kept only in part, so without this an owner
//! whose model loops or runs on to its ceiling has no trace of what it wrote.
//! One line per such call (a refused JSON answer, or a text answer that reached
//! its ceiling) goes to
//! `health/incomplete-answers/<owner day>.jsonl`. Nothing is written for a
//! finished answer. The daily log cleanup removes these files after about a
//! week (retention class `incomplete_answers`), and backups and portable copies
//! omit the folder.

use std::io;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_journal_config::owner_zone;

use crate::token_log::usage_for_log;

/// The folder, relative to the journal root.
pub const INCOMPLETE_ANSWERS_DIR: &str = "health/incomplete-answers";

/// Characters kept from each end of the answer. An answer up to twice this
/// long is kept whole.
const KEPT_CHARS: usize = 1_500;

pub(crate) struct IncompleteAnswer<'a> {
    pub journal_path: &'a Path,
    pub context: &'a str,
    pub model: &'a str,
    pub finish_reason: &'a str,
    pub usage: &'a Value,
    pub text: &'a str,
}

pub(crate) fn record_incomplete_answer(answer: &IncompleteAnswer<'_>) -> io::Result<()> {
    record_incomplete_answer_at(answer, Timestamp::now())
}

pub(crate) fn record_incomplete_answer_at(
    answer: &IncompleteAnswer<'_>,
    now: Timestamp,
) -> io::Result<()> {
    let chars = answer.text.chars().count();
    let mut entry = serde_json::Map::from_iter([
        (
            "timestamp".into(),
            json!(now.as_second() as f64 + f64::from(now.subsec_nanosecond()) / 1_000_000_000.0),
        ),
        ("context".into(), json!(answer.context)),
        ("model".into(), json!(answer.model)),
        ("finish_reason".into(), json!(answer.finish_reason)),
        ("usage".into(), usage_for_log(answer.usage)),
        ("answer_chars".into(), json!(chars)),
    ]);
    if chars <= 2 * KEPT_CHARS {
        entry.insert("answer_head".into(), json!(answer.text));
    } else {
        let head: String = answer.text.chars().take(KEPT_CHARS).collect();
        let tail: String = answer.text.chars().skip(chars - KEPT_CHARS).collect();
        entry.insert("answer_head".into(), json!(head));
        entry.insert("answer_tail".into(), json!(tail));
    }
    let zone = owner_zone(answer.journal_path);
    let path = answer
        .journal_path
        .join(INCOMPLETE_ANSWERS_DIR)
        .join(solstone_core_time::day_key(now.to_zoned_datetime(zone).date()) + ".jsonl");
    solstone_core_journal_io::append_jsonl(&path, &Value::Object(entry)).map_err(
        |error| match error {
            solstone_core_journal_io::AppendError::Io { source, .. } => source,
        },
    )
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn answer<'a>(journal: &'a Path, text: &'a str, usage: &'a Value) -> IncompleteAnswer<'a> {
        IncompleteAnswer {
            journal_path: journal,
            context: "experiences_detect_facet",
            model: "qwen",
            finish_reason: "max_tokens",
            usage,
            text,
        }
    }

    fn only_line(journal: &Path) -> (String, Value) {
        let mut files = fs::read_dir(journal.join(INCOMPLETE_ANSWERS_DIR))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl"))
            .collect::<Vec<_>>();
        assert_eq!(files.len(), 1, "{files:?}");
        let path = files.remove(0);
        let text = fs::read_to_string(&path).unwrap();
        let lines = text.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 1);
        (
            path.file_stem().unwrap().to_string_lossy().into_owned(),
            serde_json::from_str(lines[0]).unwrap(),
        )
    }

    #[test]
    fn the_day_file_is_the_owners_day() {
        let journal = crate::validation::isolated_journal_dir("incomplete-zone");
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity": {"timezone": "America/Denver"}}"#,
        )
        .unwrap();
        // 03:00 UTC on 6 Dec is 20:00 on 5 Dec in Denver.
        let now: Timestamp = "2026-12-06T03:00:00Z".parse().unwrap();
        let usage = json!({"output_tokens": 3072});
        record_incomplete_answer_at(&answer(&journal, "{\"experiences\": [", &usage), now).unwrap();
        let (stem, line) = only_line(&journal);
        assert_eq!(stem, "20261205");
        assert_eq!(line["usage"]["output_tokens"], 3072);
        assert_eq!(line["context"], "experiences_detect_facet");
        fs::remove_dir_all(journal).unwrap();
    }

    #[test]
    fn an_answer_up_to_twice_the_kept_length_is_kept_whole() {
        let journal = crate::validation::isolated_journal_dir("incomplete-boundary");
        let whole = "é".repeat(2 * KEPT_CHARS);
        record_incomplete_answer(&answer(&journal, &whole, &json!({}))).unwrap();
        let (_, line) = only_line(&journal);
        assert_eq!(line["answer_chars"], 2 * KEPT_CHARS);
        assert_eq!(line["answer_head"], whole.as_str());
        assert!(line.get("answer_tail").is_none(), "{line}");
        fs::remove_dir_all(journal).unwrap();

        let journal = crate::validation::isolated_journal_dir("incomplete-boundary-over");
        let over = format!("{}{}", "é".repeat(KEPT_CHARS), "ü".repeat(KEPT_CHARS + 1));
        record_incomplete_answer(&answer(&journal, &over, &json!({}))).unwrap();
        let (_, line) = only_line(&journal);
        assert_eq!(line["answer_chars"], 2 * KEPT_CHARS + 1);
        assert_eq!(line["answer_head"], "é".repeat(KEPT_CHARS));
        assert_eq!(line["answer_tail"], "ü".repeat(KEPT_CHARS));
        fs::remove_dir_all(journal).unwrap();
    }
}
