// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One private dictionary per journal day. No generated text or indexed artifact.
use solstone_core_format::content::{Family, body_records, produce_chunks, resolve_spec};
use solstone_core_journal_io::{
    AtomicWriteOptions, LockOptions, StagedDirOptions, atomic_replace, create_directory_with_mode,
    day_dirs, hold_lock, publish_staged_dir_exclusive,
};
use solstone_core_segment::{list_segments, owner_deleted};
use std::{collections::BTreeMap, fs, io, path::Path};

const PRIVATE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };

pub(super) fn refresh(
    journal: &Path,
    now: jiff::Timestamp,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> io::Result<()> {
    let day = solstone_core_time::day_key(
        now.to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
            .date(),
    );
    let base = journal.join("config/glow");
    let stamp = base.join("words-day");
    let dir = base.join("words");
    let file = dir.join("current.json");
    let current = || -> io::Result<bool> {
        Ok(stamp.try_exists()? && fs::read_to_string(&stamp)? == day && file.try_exists()?)
    };
    if current()? {
        return Ok(());
    }
    create_directory_with_mode(&base, 0o700).map_err(io::Error::other)?;
    let _lock = hold_lock(&stamp, LockOptions::default()).map_err(io::Error::other)?;
    if current()? {
        return Ok(());
    }
    let words = select(journal, &day, checkpoint)?;
    let bytes = serde_json::to_vec(&words)?;
    let publish = |path: &Path| {
        atomic_replace(&path.join("current.json"), &bytes, PRIVATE).map_err(io::Error::other)
    };
    if dir.try_exists()? {
        publish(&dir)?;
    } else {
        // Until the first successful publication the bundle must serve [].
        publish_staged_dir_exclusive(
            &dir,
            StagedDirOptions {
                directory_mode: Some(0o700),
            },
            publish,
        )
        .map_err(io::Error::other)?;
    }
    atomic_replace(&stamp, day.as_bytes(), PRIVATE).map_err(io::Error::other)
}

#[derive(Default)]
struct Vocabulary(BTreeMap<String, u32>);
impl Vocabulary {
    fn add(&mut self, text: &str, weight: u32) {
        for token in text.split_whitespace() {
            let token = token.trim_matches(|c: char| !c.is_alphanumeric());
            if token.is_empty()
                || token
                    .chars()
                    .any(|c| !c.is_alphabetic() && c != '\'' && c != '-')
            {
                continue;
            }
            let word = token.to_lowercase();
            if word.encode_utf16().count() > 48
                || (word.len() < 3 && word.is_ascii())
                || matches!(
                    word.as_str(),
                    "this"
                        | "with"
                        | "and"
                        | "the"
                        | "for"
                        | "you"
                        | "from"
                        | "that"
                        | "was"
                        | "but"
                        | "they"
                        | "are"
                        | "have"
                        | "what"
                        | "there"
                        | "when"
                        | "not"
                        | "your"
                        | "out"
                        | "just"
                        | "had"
                        | "about"
                        | "would"
                        | "all"
                        | "can"
                        | "speaker"
                        | "unknown"
                        | "true"
                        | "false"
                        | "null"
                        | "https"
                        | "http"
                        | "www"
                        | "com"
                        | "json"
                        | "owner"
                        | "screen"
                        | "desktop"
                        | "application"
                        | "window"
                        | "transcript"
                )
            {
                continue;
            }
            if self.0.len() < 32768 || self.0.contains_key(&word) {
                let score = self.0.entry(word).or_default();
                *score = score.saturating_add(weight);
            }
        }
    }
    fn best(self) -> Vec<String> {
        let mut ranked = self.0.into_iter().collect::<Vec<_>>();
        ranked.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
        ranked.into_iter().take(256).map(|(word, _)| word).collect()
    }
}

fn select(
    journal: &Path,
    today: &str,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> io::Result<Vec<String>> {
    let mut words = Vocabulary::default();
    for entity in
        solstone_core_entity::load_all_journal_entities(journal).map_err(io::Error::other)?
    {
        if !entity.is_blocked()
            && let Some(name) = entity.value["name"].as_str()
        {
            words.add(name, 4);
        }
    }
    let mut days: Vec<_> = day_dirs(journal)
        .map_err(io::Error::other)?
        .into_keys()
        .filter(|d| d.as_str() <= today)
        .collect();
    days.sort();
    let mut remaining = 16 * 1024 * 1024;
    let mut visited = 0;
    for (age, day) in days.into_iter().rev().take(14).enumerate() {
        let weight = 14 - age as u32;
        for segment in list_segments(journal, &day)
            .map_err(io::Error::other)?
            .into_iter()
            .rev()
        {
            checkpoint().map_err(io::Error::other)?;
            visited += 1;
            if visited > 2048 || remaining == 0 {
                return Ok(words.best());
            }
            if owner_deleted(segment.path()).map_err(io::Error::other)? {
                continue;
            }
            for file in fs::read_dir(segment.path())? {
                let file = file?;
                if !file.file_type()?.is_file() {
                    continue;
                }
                let path = file.path();
                let rel = path
                    .strip_prefix(journal.join("chronicle"))
                    .map_err(io::Error::other)?
                    .to_string_lossy()
                    .replace('\\', "/");
                let family = resolve_spec(&rel).map(|s| s.family);
                let glow = file.file_name() == "glow.json";
                if !glow
                    && !matches!(
                        family,
                        Some(
                            Family::Audio
                                | Family::Calendar
                                | Family::BodyRecords
                                | Family::Documents
                                | Family::Sense
                                | Family::AiChat
                                | Family::StructuredImport
                                | Family::Workout
                        )
                    )
                {
                    continue;
                }
                let size = file.metadata()?.len();
                if size > remaining || size > 2 * 1024 * 1024 {
                    continue;
                }
                remaining -= size;
                let text = fs::read_to_string(path)?;
                if glow {
                    let manifest: serde_json::Value = serde_json::from_str(&text)?;
                    if manifest["source"] == "glow"
                        && manifest["owner"] == true
                        && let Some(text) = manifest["text"].as_str()
                    {
                        words.add(text, weight);
                    }
                } else if family == Some(Family::BodyRecords) {
                    for row in body_records::decode_rows(&text)? {
                        if row.kind == body_records::RowKind::Moved {
                            continue;
                        }
                        words.add(&row.label, weight);
                        for text in body_records::owner_words(&row.source, &row) {
                            words.add(&text, weight)
                        }
                    }
                } else if let Some(family) = family {
                    let produced = produce_chunks(family, &rel, &text);
                    if produced.error.is_some() {
                        return Err(io::Error::other("unreadable source"));
                    }
                    for chunk in produced.chunks {
                        words.add(&chunk.content, weight)
                    }
                }
            }
        }
    }
    Ok(words.best())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glow_words_refresh_and_recovery() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let day = root.join("chronicle/20260301");
        let voice = day.join("phone/090000_1");
        fs::create_dir_all(&voice).unwrap();
        let path = voice.join("glow.json");
        fs::write(
            &path,
            r#"{"source":"glow","owner":true,"text":"Maya maya café https://bad.example"}"#,
        )
        .unwrap();
        let body = day.join("import.apple_health/090000_3600");
        fs::create_dir_all(&body).unwrap();
        let row = body_records::BodyRow::new(
            body_records::RowKind::Reading,
            "test".into(),
            "apple_health",
            "sleep",
            "Sleep".into(),
        );
        fs::write(body.join("body.jsonl"), body_records::encode_rows(&[row])).unwrap();
        let now = "2026-03-02T12:00:00Z".parse().unwrap();
        let next = "2026-03-03T12:00:00Z".parse().unwrap();
        let words = root.join("config/glow/words/current.json");
        assert!(refresh(root, now, &|| Err("stop".into())).is_err());
        assert!(!words.parent().unwrap().exists());
        refresh(root, now, &|| Ok(())).unwrap();
        let saved = fs::read(&words).unwrap();
        let list: Vec<String> = serde_json::from_slice(&saved).unwrap();
        assert_eq!(list, ["maya", "café", "sleep"]);
        fs::write(&path, "{").unwrap();
        refresh(root, now, &|| Err("must skip".into())).unwrap();
        assert!(refresh(root, next, &|| Ok(())).is_err());
        assert_eq!(fs::read(&words).unwrap(), saved);
        fs::remove_dir_all(&voice).unwrap();
        refresh(root, next, &|| Ok(())).unwrap();
        assert_eq!(fs::read_to_string(&words).unwrap(), r#"["sleep"]"#);
    }
    #[test]
    fn glow_words_limited_by_frequency() {
        let mut v = Vocabulary::default();
        for a in 'a'..='z' {
            for b in 'a'..='z' {
                v.add(&format!("part{a}{b}"), 1)
            }
        }
        v.add("Árbol Árbol", 5);
        let words = v.best();
        assert_eq!(words.len(), 256);
        assert_eq!(words[0], "árbol");
    }
}
