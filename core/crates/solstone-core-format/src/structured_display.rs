// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-time display projection for structured JSON/JSONL journal families.
//!
//! Files stay on disk in their canonical structured schemas and SQLite FTS holds
//! canonical English chunks. At read time, Search verifies the file's SHA-256
//! digest against `files.display_stamp` and re-projects the matching chunk in
//! the owner's requested locale without touching stored files or index rows.

use std::path::Path;

use sha2::{Digest, Sha256};
use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
use solstone_core_window_catalog::ENGLISH;

use crate::content::{Family, produce_chunks, produce_chunks_for_locale, resolve_spec};
use crate::localized_chunks::LocalizedChunks;

const MAX_STRUCTURED_FILE_BYTES: usize = 32 * 1024 * 1024;

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn family(rel: &str) -> Option<Family> {
    let relative = rel.strip_prefix("chronicle/").unwrap_or(rel);
    let family = resolve_spec(relative)?.family;
    match family {
        Family::Event
        | Family::ActionLog
        | Family::StructuredImport
        | Family::AiChat
        | Family::Browser
        | Family::FacetEntity
        | Family::Observation
        | Family::Documents
        | Family::Screen
        | Family::Workout
        | Family::BodyRecords
        | Family::ProtectedVideo
        | Family::DesktopActivity
        | Family::PossibleNames => Some(family),
        _ => None,
    }
}

/// Whether `rel` belongs to a structured JSON/JSONL family projected from source bytes.
#[must_use]
pub fn indexed_path(rel: &str) -> bool {
    family(rel).is_some()
}

/// The 64-hex SHA-256 `files.display_stamp` for a structured source file.
#[must_use]
pub fn index_stamp(rel: &str, bytes: &[u8]) -> Option<String> {
    indexed_path(rel).then(|| hash(bytes))
}

/// Load and verify `rel` under `root` against `stamp`, rendering chunks in `locale`.
#[must_use]
pub fn load(root: &Path, rel: &str, stamp: &str, locale: &str) -> Option<LocalizedChunks> {
    let locale = solstone_core_window_catalog::packaged_locale(Some(locale));
    if locale == ENGLISH {
        return None;
    }
    let family = family(rel)?;
    let path = crate::paths::resolve_journal_path(root, rel).ok()?;
    let journal = JournalRoot::open(root).ok()?;
    let disk_rel = path.strip_prefix(root).ok()?;
    let bytes = read_relative_file_bounded(&journal, disk_rel, MAX_STRUCTURED_FILE_BYTES)
        .ok()??
        .bytes;
    if hash(&bytes) != stamp {
        return None;
    }
    let text = std::str::from_utf8(&bytes).ok()?;
    let logical_rel = rel.strip_prefix("chronicle/").unwrap_or(rel);
    LocalizedChunks::pair(
        produce_chunks(family, logical_rel, text).chunks,
        produce_chunks_for_locale(family, logical_rel, text, locale).chunks,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexed_structured_verifies_stamp_and_rejects_drift_and_traversal() {
        let dir = tempfile::tempdir().unwrap();
        let rel = "20261004/import.strava/070200_300/workout.json";
        let path = dir.path().join("chronicle").join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let bytes = br#"{"tile":{"index":0,"count":1},"workout":{"name":"Morning Run","type":"Run","start":"2026-10-04T07:02:00-06:00","elapsed_seconds":1800}}"#;
        std::fs::write(&path, bytes).unwrap();
        let stamp = index_stamp(rel, bytes).unwrap();
        assert_eq!(stamp.len(), 64);

        // English returns None (no-op projection).
        assert!(load(dir.path(), rel, &stamp, ENGLISH).is_none());
        // Traversal rejected.
        assert!(load(dir.path(), "../outside.json", &stamp, "en-XA").is_none());
        // Wrong stamp rejected.
        assert!(load(dir.path(), rel, &"0".repeat(64), "en-XA").is_none());

        // When packaged with a non-English locale (e.g. private en-XA build), projection succeeds.
        let locale = solstone_core_window_catalog::packaged_locale(Some("en-XA"));
        if locale != ENGLISH {
            let loaded = load(dir.path(), rel, &stamp, locale).unwrap();
            let english = produce_chunks(Family::Workout, rel, std::str::from_utf8(bytes).unwrap())
                .chunks[0]
                .content
                .trim()
                .to_owned();
            let shown = loaded.get(0, &english).expect("localized workout chunk");
            assert_ne!(shown, english);
            assert!(shown.contains("Morning Run"));
            assert!(loaded.get(0, "wrong english").is_none());
        }
    }

    /// Whether `rel` is loaded when it is stored at `place`.
    fn loads(place: &[&str], rel: &str) -> bool {
        let dir = tempfile::tempdir().unwrap();
        let bytes = br#"{"narrative":"Reviewed the porch plan.","content_type":"planning"}"#;
        let path = place
            .iter()
            .fold(dir.path().to_owned(), |path, part| path.join(part));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
        let stamp = index_stamp(rel, bytes).expect("an indexed path");
        load(dir.path(), rel, &stamp, "fr").is_some()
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
                "screen.json"
            ],
            "20260202/desk/080000_60/talents/screen.json"
        ));
        assert!(!loads(
            &[".trash", "x", "files", "talents", "screen.json"],
            ".trash/x/files/talents/screen.json"
        ));
    }

    #[cfg(unix)]
    #[test]
    fn a_path_with_a_backslash_is_never_loaded() {
        assert!(!loads(
            &[
                "chronicle",
                "20260202",
                "a\\b",
                "080000_60",
                "talents",
                "screen.json"
            ],
            "20260202/a\\b/080000_60/talents/screen.json"
        ));
    }

    #[test]
    fn facet_entity_projects_locale_list_separators_end_to_end() {
        let dir = tempfile::tempdir().unwrap();
        let rel = "facets/work/entities/20260401.jsonl";
        let path = dir.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let bytes = br#"{"type":"Person","name":"Ada Reyes","description":"Met at the studio.","tags":["Home","Work, personal","Urgent"],"aka":["Ada","A. Reyes"],"segments":["s1","s2"]}"#;
        std::fs::write(&path, bytes).unwrap();
        let stamp = index_stamp(rel, bytes).unwrap();
        let english = produce_chunks(
            Family::FacetEntity,
            rel,
            std::str::from_utf8(bytes).unwrap(),
        )
        .chunks[0]
            .content
            .trim()
            .to_owned();
        assert!(english.contains("**Tags:** Home, Work, personal, Urgent"));
        assert!(english.contains("**Also known as:** Ada, A. Reyes"));

        for locale in ["ja", "zh-Hans", "my", "th"] {
            let expected_tags =
                solstone_core_window_catalog::list(locale, &["Home", "Work, personal", "Urgent"]);
            let expected_aka = solstone_core_window_catalog::list(locale, &["Ada", "A. Reyes"]);
            let loaded = load(dir.path(), rel, &stamp, locale).expect("localized facet entity");
            let shown = loaded.get(0, &english).expect("matching english chunk");
            assert!(shown.contains(&expected_tags), "{locale}: {shown}");
            assert!(shown.contains(&expected_aka), "{locale}: {shown}");
            assert!(!shown.contains("Home, Work, personal"), "{locale}: {shown}");

            let owner_text = crate::content::owner_facet_entity_text(shown, locale);
            let owner_excerpt = crate::content::owner_facet_entity_excerpt(shown, locale);
            assert!(
                owner_text.contains(&expected_tags),
                "{locale}: {owner_text}"
            );
            assert!(owner_text.contains(&expected_aka), "{locale}: {owner_text}");
            assert!(!owner_text.contains("Segments"), "{locale}: {owner_text}");
            assert!(
                owner_excerpt.contains(&expected_tags),
                "{locale}: {owner_excerpt}"
            );
            assert!(
                owner_excerpt.contains(&expected_aka),
                "{locale}: {owner_excerpt}"
            );
            assert!(
                !owner_excerpt.contains("Segments"),
                "{locale}: {owner_excerpt}"
            );
        }
    }
}
