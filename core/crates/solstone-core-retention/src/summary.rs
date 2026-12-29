// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only storage accounting for the Settings surface and shared custody helpers.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, BufRead};
use std::path::Path;

use serde_json::Value;
use solstone_core_format::audio_archive::{
    AUDIO_ARCHIVE_PLACEMENT_FILENAME, AudioArchivePlacement, is_audio_archive_transcript_name,
};
use solstone_core_journal_io::paths::{PathOrDay, day_dirs, iter_segments};

use crate::{
    ContentName, MediaClassifier, content::JournalMedia, original_deletion, original_trash,
};

/// Import streams whose segments never keep a raw recording. A picture some of
/// them bring in is read, kept as a small copy and removed.
const NON_MEDIA_IMPORT_STREAMS: &[&str] = &[
    "import.apple_health",
    "import.apple_journal",
    "import.apple_notes",
    "import.calendar",
    "import.chatgpt",
    "import.claude",
    "import.document",
    "import.evernote",
    "import.facebook",
    "import.instagram",
    "import.garmin",
    "import.gemini",
    "import.granola",
    "import.linkedin",
    "import.mem",
    "import.obsidian",
    "import.old_blogs",
    "import.oura",
    "import.strava",
];

/// Whether `stream` is a known import stream that never keeps raw media files.
#[must_use]
pub fn is_non_media_import_stream(stream: &str) -> bool {
    NON_MEDIA_IMPORT_STREAMS.contains(&stream)
        || solstone_core_format::content::segment_items::chat_stream(stream)
}

/// Collect journal-relative segment paths belonging to imports that explicitly
/// opted out of keeping originals (`keep_original_at_import == false`).
///
/// Strictly skips hidden/staging directories under `imports/` (including `.uploads/`).
#[must_use]
pub fn import_segments_without_originals(journal_root: &Path) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    let imports_dir = journal_root.join("imports");
    let Ok(entries) = fs::read_dir(imports_dir) else {
        return result;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.starts_with('.') {
            continue;
        }
        let dir = entry.path();
        let keep_choice = fs::read(dir.join("import.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|meta| meta.get("keep_original_at_import")?.as_bool());
        if keep_choice != Some(false) {
            continue;
        }
        collect_import_segment_rels(&dir, &mut result);
    }
    result
}

fn collect_import_segment_rels(import_dir: &Path, out: &mut BTreeSet<String>) {
    if let Some(record) = fs::read(import_dir.join("imported.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        && let Some(segments) = record.get("segments").and_then(Value::as_array)
    {
        for segment in segments {
            if let (Some(day), Some(stream), Some(key)) = (
                segment.get("day").and_then(Value::as_str),
                segment.get("stream").and_then(Value::as_str),
                segment.get("segment").and_then(Value::as_str),
            ) {
                out.insert(crate::layout::segment_rel(day, stream, key));
            }
        }
    }
    if let Some(record) = fs::read(import_dir.join("audio-import.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
    {
        for segment in ["created_segments", "earlier_segments"]
            .into_iter()
            .filter_map(|name| record.get(name).and_then(Value::as_array))
            .flatten()
        {
            if let (Some(day), Some(stream), Some(key)) = (
                segment.get("day").and_then(Value::as_str),
                segment.get("stream").and_then(Value::as_str),
                segment.get("key").and_then(Value::as_str),
            ) {
                out.insert(crate::layout::segment_rel(day, stream, key));
            }
        }
    }
}

/// Collect raw media filenames explicitly expected by a segment's manifests
/// (`placement.json` or `ingest.json`).
#[must_use]
pub fn manifest_expected_raw_names(segment_dir: &Path) -> BTreeSet<String> {
    let mut expected = BTreeSet::new();
    let placement_path = segment_dir.join(AUDIO_ARCHIVE_PLACEMENT_FILENAME);
    if let Ok(bytes) = fs::read(&placement_path)
        && let Ok(placement) = serde_json::from_slice::<AudioArchivePlacement>(&bytes)
    {
        for part in placement.parts {
            expected.insert(part.stored_name);
        }
    }
    let ingest_path = segment_dir.join("ingest.json");
    if let Ok(bytes) = fs::read(&ingest_path)
        && let Ok(value) = serde_json::from_slice::<Value>(&bytes)
        && let Some(files) = value.get("files").and_then(Value::as_object)
    {
        for name in files.keys() {
            if ContentName::new(name).is_some_and(|valid| JournalMedia.is_owner_media(&valid)) {
                expected.insert(name.clone());
            }
        }
    }
    expected
}

/// Read the `raw` filename declared in a transcript sidecar's first JSONL header, if any.
#[must_use]
pub fn sidecar_declared_raw_name(path: &Path) -> Option<String> {
    // Only the header is read: a screen transcript can run to megabytes.
    let mut reader = io::BufReader::new(fs::File::open(path).ok()?);
    let mut line = String::new();
    while reader.read_line(&mut line).ok()? != 0 {
        if line.trim().is_empty() {
            line.clear();
            continue;
        }
        let value: Value = serde_json::from_str(line.trim()).ok()?;
        return value
            .get("raw")
            .and_then(Value::as_str)
            .and_then(ContentName::new)
            .filter(|name| JournalMedia.is_owner_media(name))
            .map(ContentName::into_string);
    }
    None
}

/// Whether `path` is a Granola text-note `audio.jsonl` (which never had raw audio).
#[must_use]
pub fn is_granola_only_jsonl(path: &Path) -> bool {
    solstone_core_processing_record::jsonl_has_row_with_key(
        path,
        solstone_core_format::content::granola::HEADER_KEY,
    ) && !solstone_core_processing_record::jsonl_has_row_with_key(
        path,
        solstone_core_processing_record::vocab::AUDIO_TRANSCRIPT_ROW_KEY,
    )
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StorageSummary {
    pub raw_media_bytes: u64,
    pub derived_bytes: u64,
    pub total_segments: u64,
    pub segments_with_raw: u64,
    pub segments_purged: u64,
    pub segments_missing_unrecorded: u64,
    pub segments_damaged_zero_byte: u64,
}

impl StorageSummary {
    pub fn raw_media_human(self) -> String {
        human_bytes(self.raw_media_bytes)
    }

    pub fn derived_human(self) -> String {
        human_bytes(self.derived_bytes)
    }

    fn merge(&mut self, other: Self) {
        self.raw_media_bytes = self.raw_media_bytes.saturating_add(other.raw_media_bytes);
        self.derived_bytes = self.derived_bytes.saturating_add(other.derived_bytes);
        self.total_segments = self.total_segments.saturating_add(other.total_segments);
        self.segments_with_raw = self
            .segments_with_raw
            .saturating_add(other.segments_with_raw);
        self.segments_purged = self.segments_purged.saturating_add(other.segments_purged);
        self.segments_missing_unrecorded = self
            .segments_missing_unrecorded
            .saturating_add(other.segments_missing_unrecorded);
        self.segments_damaged_zero_byte = self
            .segments_damaged_zero_byte
            .saturating_add(other.segments_damaged_zero_byte);
    }
}

pub fn compute_storage_summary(journal_root: &Path) -> io::Result<StorageSummary> {
    let day_dirs = day_dirs(journal_root)
        .map_err(io::Error::other)?
        .into_iter()
        .collect::<Vec<_>>();
    let import_no_media = import_segments_without_originals(journal_root);
    let trashed_segments = original_trash::segments_with_originals_in_trash(journal_root);

    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        // Parallel directory walks contend on musl’s process-wide allocator.
        .clamp(1, if cfg!(target_env = "musl") { 3 } else { 8 })
        .min(day_dirs.len().max(1));

    if workers <= 1 || day_dirs.len() < 8 {
        let mut summary = StorageSummary::default();
        for (day_name, day_path) in &day_dirs {
            summary.merge(summarize_day(
                journal_root,
                day_name,
                day_path,
                &import_no_media,
                &trashed_segments,
            )?);
        }
        return Ok(summary);
    }

    let chunk_size = day_dirs.len().div_ceil(workers);
    let results: Vec<io::Result<StorageSummary>> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in day_dirs.chunks(chunk_size) {
            let import_ref = &import_no_media;
            let trash_ref = &trashed_segments;
            handles.push(scope.spawn(move || -> io::Result<StorageSummary> {
                let mut local = StorageSummary::default();
                for (day_name, day_path) in chunk {
                    local.merge(summarize_day(
                        journal_root,
                        day_name,
                        day_path,
                        import_ref,
                        trash_ref,
                    )?);
                }
                Ok(local)
            }));
        }
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err(io::Error::other("storage summary worker panicked")))
            })
            .collect()
    });
    let mut summary = StorageSummary::default();
    for part in results {
        summary.merge(part?);
    }
    Ok(summary)
}

fn summarize_day(
    journal_root: &Path,
    day_name: &str,
    day_path: &Path,
    import_no_media: &BTreeSet<String>,
    trashed_segments: &BTreeSet<String>,
) -> io::Result<StorageSummary> {
    let mut summary = StorageSummary::default();
    let segments =
        iter_segments(journal_root, PathOrDay::Directory(day_path)).map_err(io::Error::other)?;
    for segment in segments {
        // A recording the owner deleted keeps its folder. What is still in it
        // takes up space, so only the number of recordings leaves it out.
        if !solstone_core_segment::owner_deleted(segment.path()).map_err(io::Error::other)? {
            summary.total_segments = summary.total_segments.saturating_add(1);
        }
        let facts = segment_facts(segment.path(), true)?;
        summary.raw_media_bytes = summary.raw_media_bytes.saturating_add(facts.raw_bytes);
        summary.derived_bytes = summary.derived_bytes.saturating_add(facts.derived_bytes);
        if facts.has_zero_byte_raw {
            summary.segments_damaged_zero_byte =
                summary.segments_damaged_zero_byte.saturating_add(1);
        }
        if facts.has_non_zero_raw {
            summary.segments_with_raw = summary.segments_with_raw.saturating_add(1);
            continue;
        }
        if facts.has_zero_byte_raw {
            // Only 0-byte raw files exist: accounted under damaged_zero_byte, never purged or with_raw.
            continue;
        }
        let recorded = if facts.has_events_file {
            original_deletion::recorded_original_deletions(segment.path())
        } else {
            Default::default()
        };
        let expected_manifests = if facts.has_placement_file || facts.has_ingest_file {
            manifest_expected_raw_names(segment.path())
        } else {
            BTreeSet::new()
        };
        let expects_raw = !recorded.is_empty()
            || !expected_manifests.is_empty()
            || has_media_sidecar_in(segment.path(), &facts.jsonl_candidates);
        if !expects_raw {
            continue;
        }
        let stream_name = segment
            .record_identity()
            .ok()
            .map(|identity| identity.stream.to_owned())
            .unwrap_or_default();
        let seg_name = segment
            .name()
            .to_str()
            .map(str::to_owned)
            .unwrap_or_default();
        let seg_rel = crate::layout::segment_rel(day_name, &stream_name, &seg_name);
        let import_without_media =
            is_non_media_import_stream(&stream_name) || import_no_media.contains(&seg_rel);
        if !recorded.is_empty() || import_without_media {
            summary.segments_purged = summary.segments_purged.saturating_add(1);
        } else if trashed_segments.contains(&seg_rel) {
            // Recoverable in Trash: neither purged nor missing-unrecorded.
        } else {
            // Unrecorded missing original (including owner-acknowledged ones,
            // which silence integrity alerts without turning loss into purged).
            summary.segments_missing_unrecorded =
                summary.segments_missing_unrecorded.saturating_add(1);
        }
    }
    Ok(summary)
}

/// Whether the segment's text came from a file that should still be there.
/// Terminal captures (`tmux_<session>_screen.jsonl`) are recorded as text, so
/// they never had an original to keep.
fn has_media_sidecar_in(segment_path: &Path, jsonl_candidates: &[String]) -> bool {
    for name_str in jsonl_candidates {
        if name_str == "screen.jsonl"
            || (name_str.ends_with("_screen.jsonl") && !name_str.starts_with("tmux_"))
            || is_audio_archive_transcript_name(name_str)
        {
            return true;
        }
    }
    for name_str in jsonl_candidates {
        let path = segment_path.join(name_str);
        if (name_str == "audio.jsonl" && !is_granola_only_jsonl(&path))
            || solstone_core_processing_record::is_transcribe_output(&path)
        {
            return true;
        }
    }
    false
}

#[derive(Default)]
struct SegmentFacts {
    raw_bytes: u64,
    derived_bytes: u64,
    has_non_zero_raw: bool,
    has_zero_byte_raw: bool,
    has_events_file: bool,
    has_placement_file: bool,
    has_ingest_file: bool,
    jsonl_candidates: Vec<String>,
}

// A single traversal counts both categories and propagates its read errors.
// Symlink entries encountered within a segment are skipped, avoiding recursive
// cycles. Segment discovery retains the shared iter_segments contract.
fn segment_facts(path: &Path, immediate: bool) -> io::Result<SegmentFacts> {
    let mut facts = SegmentFacts::default();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            let nested = segment_facts(&entry.path(), false)?;
            facts.derived_bytes = facts.derived_bytes.saturating_add(nested.derived_bytes);
        } else if kind.is_file() {
            let file_name = entry.file_name();
            let Some(name_str) = file_name.to_str().and_then(ContentName::validate) else {
                continue;
            };
            let bytes = entry.metadata()?.len();
            if JournalMedia::classify(name_str) {
                if immediate {
                    facts.raw_bytes = facts.raw_bytes.saturating_add(bytes);
                    if bytes == 0 {
                        facts.has_zero_byte_raw = true;
                    } else {
                        facts.has_non_zero_raw = true;
                    }
                }
            } else {
                facts.derived_bytes = facts.derived_bytes.saturating_add(bytes);
            }
            if immediate {
                if name_str == "events.jsonl" {
                    facts.has_events_file = true;
                } else if name_str == AUDIO_ARCHIVE_PLACEMENT_FILENAME {
                    facts.has_placement_file = true;
                } else if name_str == "ingest.json" {
                    facts.has_ingest_file = true;
                }
                if name_str.ends_with(".jsonl") {
                    facts.jsonl_candidates.push(name_str.to_owned());
                }
            }
        }
    }
    Ok(facts)
}

pub fn human_bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut shown = format!("{bytes} B");
    for unit in ["KB", "MB", "GB", "TB", "PB"] {
        if value < 1000.0 {
            break;
        }
        value /= 1000.0;
        shown = format!("{value:.1} {unit}");
    }
    shown
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use std::fs;

    use super::{compute_storage_summary, human_bytes};
    use crate::original_deletion::record_original_missing_acknowledged;
    use tempfile::TempDir;

    #[test]
    fn summary_counts_mixed_case_photos_and_hidden_files_separately() -> std::io::Result<()> {
        let root = TempDir::new()?;
        let segment = root.path().join("chronicle/20261024/phone/090000_60");
        fs::create_dir_all(&segment)?;
        fs::write(segment.join("photo.JpG"), "photo")?;
        fs::write(segment.join(".flac"), "abc")?;
        let summary = compute_storage_summary(root.path())?;
        assert_eq!(summary.raw_media_bytes, 5);
        assert_eq!(summary.derived_bytes, 3);
        Ok(())
    }

    #[test]
    fn headered_speech_counts_as_purged_only_with_recorded_deletion_otherwise_missing_unrecorded()
    -> std::io::Result<()> {
        let temporary = TempDir::new()?;
        let speech_purged = temporary
            .path()
            .join("chronicle/20261024/phone.audio/090000_60");
        let speech_missing = temporary
            .path()
            .join("chronicle/20261024/phone.audio/093000_60");
        let other = temporary
            .path()
            .join("chronicle/20261024/phone.audio/100000_60");
        fs::create_dir_all(&speech_purged)?;
        fs::create_dir_all(&speech_missing)?;
        fs::create_dir_all(&other)?;
        fs::write(
            speech_purged.join("note-0.jsonl"),
            "{\"_solstone_processing\":{\"handler\":\"transcribe\"}}\n",
        )?;
        fs::write(
            speech_purged.join("events.jsonl"),
            "{\"tract\":\"retention\",\"event\":\"original_deleted\",\"ts\":1000,\"name\":\"note-0.flac\",\"class\":\"policy_raw_release\"}\n",
        )?;
        fs::write(
            speech_missing.join("note-0.jsonl"),
            "{\"_solstone_processing\":{\"handler\":\"transcribe\"}}\n",
        )?;
        fs::write(other.join("note-0.jsonl"), "{\"event\":\"accepted\"}\n")?;
        let summary = compute_storage_summary(temporary.path())?;
        assert_eq!(summary.total_segments, 3);
        assert_eq!(summary.segments_purged, 1);
        assert_eq!(summary.segments_missing_unrecorded, 1);
        assert_eq!(summary.segments_with_raw, 0);
        assert_eq!(summary.segments_damaged_zero_byte, 0);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn recursive_accounting_skips_descendant_symlink_cycles() -> std::io::Result<()> {
        let temporary = TempDir::new()?;
        let segment = temporary.path().join("chronicle/20260810/tmux/090000_300");
        fs::create_dir_all(&segment)?;
        fs::write(segment.join("notes.md"), "abc")?;
        std::os::unix::fs::symlink(&segment, segment.join("cycle"))?;
        let summary = compute_storage_summary(temporary.path())?;
        assert_eq!(summary.derived_bytes, 3);
        assert_eq!(summary.total_segments, 1);
        Ok(())
    }

    #[test]
    fn a_deleted_recording_is_not_counted_but_what_it_left_still_takes_space() -> std::io::Result<()>
    {
        let temporary = TempDir::new()?;
        let stream = temporary.path().join("chronicle/20260810/tmux");
        for key in ["090000_300", "100000_300", "110000_300"] {
            fs::create_dir_all(stream.join(key))?;
            fs::write(stream.join(key).join("notes.md"), "abc")?;
        }
        fs::write(stream.join("100000_300/tombstone.json"), "{}")?;
        fs::create_dir(stream.join(".removing_110000_300"))?;
        let summary = compute_storage_summary(temporary.path())?;
        assert_eq!(summary.total_segments, 1);
        assert_eq!(summary.derived_bytes, 11);
        Ok(())
    }

    #[test]
    fn unavailable_chronicle_is_not_reported_as_empty() -> std::io::Result<()> {
        let temporary = TempDir::new()?;
        assert_eq!(compute_storage_summary(temporary.path())?.total_segments, 0);
        fs::write(temporary.path().join("chronicle"), "not a directory")?;
        assert!(compute_storage_summary(temporary.path()).is_err());
        Ok(())
    }

    #[test]
    fn populated_storage_accounting_distinguishes_purged_missing_acknowledged_and_zero_byte()
    -> Result<(), Box<dyn std::error::Error>> {
        let temporary = TempDir::new()?;
        let with_raw = temporary.path().join("chronicle/20260810/tmux/090000_300");
        let purged = temporary.path().join("chronicle/20260810/tmux/100000_300");
        let missing = temporary.path().join("chronicle/20260810/tmux/110000_300");
        let acknowledged = temporary.path().join("chronicle/20260810/tmux/120000_300");
        let zero_byte = temporary.path().join("chronicle/20260810/tmux/130000_300");
        let pre_transcribe_missing = temporary.path().join("chronicle/20260810/tmux/140000_300");
        let bare = temporary
            .path()
            .join("chronicle/20260811/screen/090000_120");
        for path in [
            &with_raw,
            &purged,
            &missing,
            &acknowledged,
            &zero_byte,
            &pre_transcribe_missing,
            &bare,
        ] {
            fs::create_dir_all(path)?;
        }
        fs::write(with_raw.join("audio.flac"), vec![0_u8; 4096])?;
        fs::write(with_raw.join("monitor_1_diff.png"), vec![0_u8; 2048])?;
        fs::write(with_raw.join("audio.jsonl"), b"{\"seeded\": true}\n")?;
        fs::write(purged.join("audio.jsonl"), b"{\"seeded\": true}\n")?;
        fs::write(
            purged.join("events.jsonl"),
            b"{\"tract\":\"retention\",\"event\":\"original_deleted\",\"ts\":1000,\"name\":\"audio.flac\",\"class\":\"owner_raw_release\"}\n",
        )?;
        fs::write(missing.join("audio.jsonl"), b"{\"seeded\": true}\n")?;
        fs::write(acknowledged.join("audio.jsonl"), b"{\"seeded\": true}\n")?;
        record_original_missing_acknowledged(&acknowledged, Some("audio.flac"), 2000)
            .map_err(std::io::Error::other)?;
        fs::write(zero_byte.join("audio.flac"), b"")?;
        fs::write(
            pre_transcribe_missing.join("ingest.json"),
            b"{\"schema_version\":1,\"requested_segment\":\"140000_300\",\"files\":{\"audio.flac\":{\"sha256\":\"aaaa\",\"size\":10}}}\n",
        )?;
        fs::write(bare.join("notes.md"), b"seeded\n")?;

        let summary = compute_storage_summary(temporary.path())?;
        assert_eq!(summary.total_segments, 7);
        assert_eq!(summary.segments_with_raw, 1);
        assert_eq!(summary.segments_purged, 1);
        assert_eq!(summary.segments_missing_unrecorded, 3);
        assert_eq!(summary.segments_damaged_zero_byte, 1);
        assert_eq!(summary.raw_media_bytes, 6144);
        assert_eq!(summary.raw_media_human(), "6.1 KB");
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(999), "999 B");
        assert_eq!(human_bytes(1000_u64.pow(5)), "1.0 PB");
        Ok(())
    }

    #[test]
    fn import_without_media_and_trashed_originals_are_not_missing_unrecorded()
    -> Result<(), Box<dyn std::error::Error>> {
        let temporary = TempDir::new()?;
        let root = temporary.path();
        let import_seg = root.join("chronicle/20261010/import.audio/090000_300");
        fs::create_dir_all(&import_seg)?;
        fs::write(import_seg.join("audio.jsonl"), b"{\"text\":\"hello\"}\n")?;
        let import_dir = root.join("imports/20261010_090000");
        fs::create_dir_all(&import_dir)?;
        fs::write(
            import_dir.join("import.json"),
            b"{\"keep_original_at_import\":false}\n",
        )?;
        fs::write(
            import_dir.join("imported.json"),
            b"{\"source_type\":\"audio\",\"segments\":[{\"day\":\"20261010\",\"stream\":\"import.audio\",\"segment\":\"090000_300\"}]}\n",
        )?;
        // Hidden staging uploads dir must never interfere.
        fs::create_dir_all(root.join("imports/.uploads/abc"))?;
        fs::write(root.join("imports/.uploads/abc/import.json"), b"{bad")?;

        // Segment whose original was moved to recoverable trash.
        let trashed_seg = root.join("chronicle/20261010/field/100000_300");
        fs::create_dir_all(&trashed_seg)?;
        fs::write(trashed_seg.join("audio.jsonl"), b"{\"text\":\"world\"}\n")?;
        fs::write(trashed_seg.join("audio.flac"), b"raw bytes")?;
        crate::original_trash::trash_originals(
            root,
            &crate::Target {
                day: "20261010".to_owned(),
                stream: "field".to_owned(),
                dir: "100000_300".to_owned(),
            },
            vec!["audio.flac".to_owned()],
            solstone_core_removals::Action::OriginalsRelease,
            solstone_core_removals::Surface::Web {
                page: solstone_core_removals::Page::Health,
            },
            &|| Ok(()),
        )
        .unwrap();

        let summary = compute_storage_summary(root)?;
        assert_eq!(summary.total_segments, 2);
        assert_eq!(summary.segments_purged, 2);
        assert_eq!(summary.segments_missing_unrecorded, 0);
        Ok(())
    }

    #[test]
    fn a_terminal_capture_has_no_original_to_miss() -> Result<(), Box<dyn std::error::Error>> {
        let temporary = TempDir::new()?;
        let root = temporary.path();
        let row = b"{\"text\":\"cargo test\"}\n";
        for (stream, file) in [
            ("laptop.tmux", "tmux_main_screen.jsonl"),
            ("laptop.screen", "center_DP-1_screen.jsonl"),
        ] {
            let segment = root.join(format!("chronicle/20261011/{stream}/090000_300"));
            fs::create_dir_all(&segment)?;
            fs::write(segment.join(file), row)?;
        }
        let summary = compute_storage_summary(root)?;
        assert_eq!(summary.total_segments, 2);
        assert_eq!(summary.segments_missing_unrecorded, 1);
        Ok(())
    }
}
