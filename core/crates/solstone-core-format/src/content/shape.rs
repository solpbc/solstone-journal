// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::{ContentResolution, Family, RawPerceptFamily, classify_file};

/// Basename of the reserved per-directory written-shape sidecar.
pub const SHAPE_SIDECAR_BASENAME: &str = "shape.json";

/// Map a written PascalCase shape name onto a content resolution.
///
/// The writable names are the ordinary content families and two unindexed
/// raw-percept families. Path-owned families cannot be selected by sidecar.
pub fn parse_shape_name(name: &str) -> Option<ContentResolution> {
    Some(match name {
        "Markdown" => ContentResolution::Indexed(Family::Markdown),
        "Event" => ContentResolution::Indexed(Family::Event),
        "Activity" => ContentResolution::Indexed(Family::Activity),
        "ActionLog" => ContentResolution::Indexed(Family::ActionLog),
        "StructuredImport" => ContentResolution::Indexed(Family::StructuredImport),
        "AiChat" => ContentResolution::Indexed(Family::AiChat),
        "Browser" => ContentResolution::Indexed(Family::Browser),
        "DayAccumulator" => ContentResolution::Indexed(Family::DayAccumulator),
        "FacetEntity" => ContentResolution::Indexed(Family::FacetEntity),
        "Observation" => ContentResolution::Indexed(Family::Observation),
        "Documents" => ContentResolution::Indexed(Family::Documents),
        "Screen" => ContentResolution::Indexed(Family::Screen),
        "Sense" => ContentResolution::Indexed(Family::Sense),
        "MorningBriefing" => ContentResolution::Indexed(Family::MorningBriefing),
        "Audio" => ContentResolution::Unindexed(RawPerceptFamily::Audio),
        "RawScreen" => ContentResolution::Unindexed(RawPerceptFamily::RawScreen),
        _ => return None,
    })
}

enum WrittenLookup {
    Absent,
    Omitted,
    Hit(ContentResolution),
    Unusable,
}

/// Resolve a content file's chunking shape, preferring a sibling `shape.json`.
/// A sidecar must never change the source's index disposition or connection reach.
///
/// The sidecar lives in the same directory as `content_path`. Only a proven
/// absence (`NotFound`) or an omitted basename key falls through to the
/// path-derived [`classify`]. Anything that exists must yield a usable written
/// value or the file is [`ContentResolution::Unrecognized`].
pub fn resolve_content_shape(content_path: &Path, rel: &str) -> ContentResolution {
    if super::transactions::is_purchase_sense(rel) {
        return ContentResolution::Unrecognized;
    }
    if let Some(spec) = super::resolve_spec(rel)
        && matches!(
            spec.family,
            Family::AgentMemory
                | Family::Workout
                | Family::Glow
                | Family::BodyRecords
                | Family::TransactionRows
                | Family::ProtectedVideo
                | Family::DesktopActivity
                | Family::ScreenText
                | Family::Calendar
                | Family::PossibleNames
                | Family::Audio
                | Family::Experience
        )
    {
        return ContentResolution::Indexed(spec.family);
    }
    match lookup_written_shape(content_path) {
        WrittenLookup::Absent | WrittenLookup::Omitted => classify_file(content_path, rel),
        WrittenLookup::Hit(resolution) => resolution,
        WrittenLookup::Unusable => ContentResolution::Unrecognized,
    }
}

fn lookup_written_shape(content_path: &Path) -> WrittenLookup {
    let sidecar = content_path.with_file_name(SHAPE_SIDECAR_BASENAME);
    match fs::symlink_metadata(&sidecar) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => WrittenLookup::Absent,
        Err(_) => WrittenLookup::Unusable,
        Ok(meta) if meta.file_type().is_dir() => WrittenLookup::Unusable,
        Ok(_) => match fs::read(&sidecar) {
            Err(_) => WrittenLookup::Unusable,
            Ok(bytes) => interpret_sidecar(&bytes, content_path),
        },
    }
}

fn interpret_sidecar(bytes: &[u8], content_path: &Path) -> WrittenLookup {
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
        return WrittenLookup::Unusable;
    };
    let Some(object) = value.as_object() else {
        return WrittenLookup::Unusable;
    };
    let Some(basename) = content_path.file_name().and_then(|name| name.to_str()) else {
        return WrittenLookup::Unusable;
    };
    match object.get(basename) {
        None => WrittenLookup::Omitted,
        Some(value) => {
            let Some(name) = value.as_str() else {
                return WrittenLookup::Unusable;
            };
            match parse_shape_name(name) {
                Some(resolution) => WrittenLookup::Hit(resolution),
                None => WrittenLookup::Unusable,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::test_support::reserve_temp_path;

    const CHAT_REL: &str = "20260804/chat/120000_60/chat.jsonl";
    const BROWSER_REL: &str = "20260804/workstation/120000_60/browser_tab.jsonl";

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = reserve_temp_path(&format!("solstone-core-format-shape-{name}"));
            fs::create_dir_all(&path).expect("create temporary directory");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn write(path: &Path, text: impl AsRef<[u8]>) {
        fs::create_dir_all(path.parent().expect("file parent")).expect("create file parent");
        fs::write(path, text).expect("write fixture file");
    }

    fn content_path(root: &Path, rel: &str) -> PathBuf {
        let path = root.join(rel);
        write(&path, b"{}\n");
        path
    }

    #[test]
    fn parse_shape_name_accepts_the_sixteen_names() {
        let indexed = [
            ("Markdown", Family::Markdown),
            ("Event", Family::Event),
            ("Activity", Family::Activity),
            ("ActionLog", Family::ActionLog),
            ("StructuredImport", Family::StructuredImport),
            ("AiChat", Family::AiChat),
            ("Browser", Family::Browser),
            ("DayAccumulator", Family::DayAccumulator),
            ("FacetEntity", Family::FacetEntity),
            ("Observation", Family::Observation),
            ("Documents", Family::Documents),
            ("Screen", Family::Screen),
            ("Sense", Family::Sense),
            ("MorningBriefing", Family::MorningBriefing),
        ];
        for (name, family) in indexed {
            assert_eq!(
                parse_shape_name(name),
                Some(ContentResolution::Indexed(family)),
                "{name}"
            );
        }
        assert_eq!(
            parse_shape_name("Audio"),
            Some(ContentResolution::Unindexed(RawPerceptFamily::Audio))
        );
        assert_eq!(
            parse_shape_name("RawScreen"),
            Some(ContentResolution::Unindexed(RawPerceptFamily::RawScreen))
        );
        for name in ["markdown", "", "IndexedElsewhere"] {
            assert_eq!(parse_shape_name(name), None, "{name:?}");
        }
        assert_eq!(parse_shape_name("AgentMemory"), None);
    }

    #[test]
    fn absent_sidecar_uses_derived_classify() {
        let temporary = TempDir::new("absent");
        let path = content_path(&temporary.path, BROWSER_REL);
        assert_eq!(
            resolve_content_shape(&path, BROWSER_REL),
            ContentResolution::Indexed(Family::Browser)
        );
    }

    #[test]
    fn transcribe_header_recognizes_only_segment_speech_without_granting_a_category() {
        let temporary = TempDir::new("transcribe-header");
        let rel = "20261024/phone.audio/120000_60/note-0.jsonl";
        let path = content_path(&temporary.path, rel);
        assert_eq!(
            resolve_content_shape(&path, rel),
            ContentResolution::Unrecognized
        );
        write(
            &path,
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"analyzed\"}}\n{\"text\":\"a recorded sentence\"}\n",
        );
        assert_eq!(
            resolve_content_shape(&path, rel),
            ContentResolution::Unindexed(RawPerceptFamily::Audio)
        );
        assert!(super::super::resolve_spec(rel).is_none());
        assert_eq!(
            super::super::classify_file(&path, "config/note-0.jsonl"),
            ContentResolution::Unrecognized
        );
        write(
            &path,
            "{\"_solstone_processing\":{\"handler\":\"describe\"}}\n",
        );
        assert_eq!(
            resolve_content_shape(&path, rel),
            ContentResolution::Unrecognized
        );
    }

    #[test]
    fn written_shape_never_changes_the_matched_disposition() {
        use crate::content::resolve_spec;

        let temporary = TempDir::new("disposition");
        let rel = "20260107/default/123456_300/talents/brief.md";
        let path = content_path(&temporary.path, rel);
        let disposition = resolve_spec(rel).expect("matched path spec").disposition;

        write(
            &path.with_file_name(SHAPE_SIDECAR_BASENAME),
            r#"{"brief.md":"Sense"}"#,
        );
        assert_eq!(
            resolve_content_shape(&path, rel),
            ContentResolution::Indexed(Family::Sense)
        );
        assert_eq!(
            resolve_spec(rel)
                .expect("path spec after sidecar")
                .disposition,
            disposition
        );
    }

    #[test]
    fn agent_memory_note_ignores_shape_sidecars_and_other_files_cannot_select_it() {
        let temporary = TempDir::new("agent-memory-shapes");
        let note_rel = format!(
            "20260107/agent-memory-{}/120000_60/note.txt",
            "a".repeat(64)
        );
        let note_path = content_path(&temporary.path, &note_rel);
        write(
            &note_path.with_file_name(SHAPE_SIDECAR_BASENAME),
            r#"{"note.txt":"Markdown"}"#,
        );
        assert_eq!(
            resolve_content_shape(&note_path, &note_rel),
            ContentResolution::Indexed(Family::AgentMemory)
        );

        let other_rel = "20260107/talents/memory.md";
        let other_path = content_path(&temporary.path, other_rel);
        write(
            &other_path.with_file_name(SHAPE_SIDECAR_BASENAME),
            r#"{"memory.md":"AgentMemory"}"#,
        );
        assert_eq!(
            resolve_content_shape(&other_path, other_rel),
            ContentResolution::Unrecognized
        );
    }

    #[test]
    fn omitted_key_uses_derived_classify() {
        let temporary = TempDir::new("omitted");
        let path = content_path(&temporary.path, BROWSER_REL);
        write(
            &path.with_file_name(SHAPE_SIDECAR_BASENAME),
            r#"{"other.jsonl":"Browser"}"#,
        );
        assert_eq!(
            resolve_content_shape(&path, BROWSER_REL),
            ContentResolution::Indexed(Family::Browser)
        );
    }

    #[test]
    fn unusable_sidecar_is_unrecognized() {
        let temporary = TempDir::new("unusable");
        let path = content_path(&temporary.path, CHAT_REL);
        let sidecar = path.with_file_name(SHAPE_SIDECAR_BASENAME);

        let cases: &[(&str, &[u8])] = &[
            ("non-json", b"not-json"),
            ("array", b"[]"),
            ("string", b"\"Chat\""),
            ("number", b"1"),
            ("null", b"null"),
            ("bool", b"true"),
            ("object-value", br#"{"chat.jsonl":{}}"#),
            ("bool-value", br#"{"chat.jsonl":true}"#),
            ("array-value", br#"{"chat.jsonl":[]}"#),
            ("number-value", br#"{"chat.jsonl":1}"#),
            ("null-value", br#"{"chat.jsonl":null}"#),
            ("unknown-spelling", br#"{"chat.jsonl":"chat"}"#),
            ("unknown-name", br#"{"chat.jsonl":"Unknown"}"#),
            ("named-chat", br#"{"chat.jsonl":"Chat"}"#),
        ];
        for (label, bytes) in cases {
            let _ = fs::remove_file(&sidecar);
            let _ = fs::remove_dir_all(&sidecar);
            write(&sidecar, bytes);
            assert_eq!(
                resolve_content_shape(&path, CHAT_REL),
                ContentResolution::Unrecognized,
                "{label}"
            );
        }

        let _ = fs::remove_file(&sidecar);
        fs::create_dir(&sidecar).expect("directory named shape.json");
        assert_eq!(
            resolve_content_shape(&path, CHAT_REL),
            ContentResolution::Unrecognized,
            "directory"
        );
        fs::remove_dir(&sidecar).expect("remove directory sidecar");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            write(&sidecar, br#"{"chat.jsonl":"Chat"}"#);
            fs::set_permissions(&sidecar, fs::Permissions::from_mode(0o000))
                .expect("chmod unreadable sidecar");
            if fs::read(&sidecar).is_ok() {
                let _ = fs::set_permissions(&sidecar, fs::Permissions::from_mode(0o644));
                return;
            }
            assert_eq!(
                resolve_content_shape(&path, CHAT_REL),
                ContentResolution::Unrecognized,
                "unreadable file"
            );
            fs::set_permissions(&sidecar, fs::Permissions::from_mode(0o644))
                .expect("restore sidecar mode");
        }
    }

    #[test]
    fn written_indexed_wins_over_derived_indexed() {
        let temporary = TempDir::new("written-indexed");
        let browser_path = content_path(&temporary.path, BROWSER_REL);
        write(
            &browser_path.with_file_name(SHAPE_SIDECAR_BASENAME),
            r#"{"browser_tab.jsonl":"Activity"}"#,
        );
        assert_eq!(
            resolve_content_shape(&browser_path, BROWSER_REL),
            ContentResolution::Indexed(Family::Activity)
        );
    }

    #[test]
    fn written_raw_percept_names_are_unindexed() {
        let temporary = TempDir::new("raw-percept");
        let path = content_path(&temporary.path, CHAT_REL);
        write(
            &path.with_file_name(SHAPE_SIDECAR_BASENAME),
            r#"{"chat.jsonl":"Audio"}"#,
        );
        assert_eq!(
            resolve_content_shape(&path, CHAT_REL),
            ContentResolution::Unindexed(RawPerceptFamily::Audio)
        );
        write(
            &path.with_file_name(SHAPE_SIDECAR_BASENAME),
            r#"{"chat.jsonl":"RawScreen"}"#,
        );
        assert_eq!(
            resolve_content_shape(&path, CHAT_REL),
            ContentResolution::Unindexed(RawPerceptFamily::RawScreen)
        );
    }

    #[test]
    fn protected_video_shape_name_is_unparsed_and_ignores_sidecar() {
        assert_eq!(parse_shape_name("ProtectedVideo"), None);

        let temporary = TempDir::new("protected-video-shapes");
        let note_rel = "20260910/desk/120000_60/120000_60_protected_video.jsonl";
        let note_path = content_path(&temporary.path, note_rel);
        write(
            &note_path.with_file_name(SHAPE_SIDECAR_BASENAME),
            r#"{"120000_60_protected_video.jsonl":"Browser"}"#,
        );
        assert_eq!(
            resolve_content_shape(&note_path, note_rel),
            ContentResolution::Indexed(Family::ProtectedVideo)
        );
    }
}
