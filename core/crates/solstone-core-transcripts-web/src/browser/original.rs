// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What one segment's named originals say, for a view that asks the owner about
//! the originals themselves. It reads with the browser preview's own
//! extractors, so a line here is the line the transcripts view would show, but
//! only from the analysis of the originals it was asked about.

use std::fs;
use std::path::Path;

use serde::Serialize;
use solstone_core_processing_record::{
    MediaKind, jsonl_has_row_with_key, media_kind, owner_voice_filtered,
    read_processing_record_header, vocab,
};

use super::preview::{
    PreviewLine, extract_audio_preview, extract_photo_preview, extract_screen_preview,
    only_screen_analysis,
};
use super::{MAX_PREVIEW_READ_BYTES, is_library_photos_stream};

/// What there is to say about the originals.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OriginalSays {
    /// Words from an audio original.
    Heard,
    /// Text from a screen or image original.
    Shown,
    /// Only a written description of a screen or image original.
    Described,
    /// It was read, and nobody spoke.
    NothingHeard,
    /// It was read, and it showed no text.
    NothingShown,
    /// Nothing has read it yet.
    NotRead,
    /// It, or what was read from it, couldn't be read.
    Unreadable,
    /// It holds something the owner chose to leave out: a photo kept private, or
    /// speech that wasn't in the owner's own voice.
    Private,
}

/// One line for a row of originals. `text` is there exactly for the first three
/// of [`OriginalSays`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct OriginalPreview {
    pub says: OriginalSays,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// The first line anything in `names` says, spoken words before a screen's
/// text. `names` are the originals of `segment`, the segment's directory name.
#[must_use]
pub fn original_preview(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    names: &[String],
) -> OriginalPreview {
    let dir = crate::segment_media::physical_segment_dir(journal_root, day, stream, segment);
    let without_text = |says| OriginalPreview { says, text: None };
    if !matches!(
        solstone_core_segment::owner_deletion_state(&dir),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    ) {
        return without_text(OriginalSays::Unreadable);
    }
    let mut originals = names
        .iter()
        .filter_map(|name| {
            let kind = media_kind(Path::new(name).extension()?.to_str()?)?;
            Some((kind, name.as_str()))
        })
        .collect::<Vec<_>>();
    originals.sort_by_key(|(kind, _)| *kind != MediaKind::Audio);

    let mut silent: Option<OriginalSays> = None;
    for (kind, name) in originals {
        match one_original(journal_root, stream, segment, &dir, kind, name) {
            Ok(found) => return found,
            // The state that asks for the most care speaks for the row.
            Err(says) => {
                if silent.is_none_or(|was| care(says) > care(was)) {
                    silent = Some(says);
                }
            }
        }
    }
    without_text(silent.unwrap_or(OriginalSays::NotRead))
}

fn care(says: OriginalSays) -> u8 {
    match says {
        OriginalSays::Unreadable => 3,
        OriginalSays::NotRead => 2,
        OriginalSays::Private => 1,
        _ => 0,
    }
}

fn one_original(
    journal_root: &Path,
    stream: &str,
    segment: &str,
    dir: &Path,
    kind: MediaKind,
    name: &str,
) -> Result<OriginalPreview, OriginalSays> {
    let original = dir.join(name);
    if is_library_photos_stream(journal_root, stream)
        && solstone_core_segment::photo_observation::library_photo_is_private(dir)
        && !crate::segment_media::independent_recording(&original)
    {
        return Err(OriginalSays::Private);
    }
    let analysis = original.with_extension("jsonl");
    let mut lines = Vec::<PreviewLine>::new();
    let mut damaged = false;
    let mut unavailable = false;
    match kind {
        MediaKind::Audio => extract_audio_preview(
            dir,
            std::slice::from_ref(&analysis),
            &[],
            0,
            false,
            1,
            &mut lines,
            &mut damaged,
        ),
        // The segment's own screen text covers every screen in it, so it speaks
        // for this one only when there is no other.
        MediaKind::Video => extract_screen_preview(
            dir,
            only_screen_analysis(dir, &analysis).then_some(segment),
            [&analysis],
            0,
            1,
            &mut lines,
            &mut damaged,
        ),
        MediaKind::Image => {
            unavailable = extract_photo_preview(
                journal_root,
                dir,
                stream,
                &[original.clone(), analysis.clone()],
                None,
                1,
                &mut lines,
                &mut damaged,
            );
        }
    }
    if let Some(line) = lines.into_iter().next() {
        let says = match (kind, line.provenance) {
            (MediaKind::Audio, _) => OriginalSays::Heard,
            (_, "extracted") => OriginalSays::Shown,
            _ => OriginalSays::Described,
        };
        return Ok(OriginalPreview {
            says,
            text: Some(line.text),
        });
    }
    let Ok(metadata) = fs::symlink_metadata(&analysis) else {
        return Err(if unavailable {
            OriginalSays::Unreadable
        } else {
            OriginalSays::NotRead
        });
    };
    let record = read_processing_record_header(&analysis);
    let state = record
        .as_ref()
        .and_then(|record| record.get("state"))
        .and_then(serde_json::Value::as_str);
    if damaged
        || unavailable
        || state == Some(vocab::STATE_FAILED)
        || fs::File::open(&analysis).is_err()
    {
        return Err(OriginalSays::Unreadable);
    }
    // Only the start of an analysis is read, so an empty start of a long one is
    // not proof that it says nothing.
    if metadata.len() > MAX_PREVIEW_READ_BYTES as u64 {
        return Err(OriginalSays::Unreadable);
    }
    let row_key = match kind {
        MediaKind::Audio => vocab::AUDIO_TRANSCRIPT_ROW_KEY,
        MediaKind::Video => vocab::SCREEN_ANALYSIS_ROW_KEY,
        MediaKind::Image => vocab::IMAGE_ANALYSIS_ROW_KEY,
    };
    let has_rows = jsonl_has_row_with_key(&analysis, row_key);
    Err(match kind {
        _ if state.is_none() && !has_rows => OriginalSays::NotRead,
        MediaKind::Audio if record.as_ref().is_some_and(owner_voice_filtered) => {
            OriginalSays::Private
        }
        // Somebody spoke, and none of it could be shown.
        MediaKind::Audio if has_rows => OriginalSays::Unreadable,
        MediaKind::Audio => OriginalSays::NothingHeard,
        MediaKind::Video | MediaKind::Image => OriginalSays::NothingShown,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &str = r#"{"_solstone_processing":{"schema":"solstone.processing.v1","state":"STATE","handler":"transcribe"}}"#;

    fn segment(files: &[(&str, String)]) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        let dir = journal.path().join("chronicle/20260805/watch/100000_300");
        fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            fs::write(dir.join(name), text).unwrap();
        }
        journal
    }

    fn header(state: &str) -> String {
        format!("{}\n", RECORD.replace("STATE", state))
    }

    fn preview(journal: &tempfile::TempDir, names: &[&str]) -> OriginalPreview {
        let names = names
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>();
        original_preview(journal.path(), "20260805", "watch", "100000_300", &names)
    }

    fn says(says: OriginalSays, text: &str) -> OriginalPreview {
        OriginalPreview {
            says,
            text: Some(text.to_owned()),
        }
    }

    // An owner decides about one original at a time: a line from the other
    // recording in the segment would describe something else.
    #[test]
    fn a_line_comes_from_the_original_it_is_about() {
        let journal = segment(&[
            (
                "audio.jsonl",
                header("analyzed") + "{\"start\":\"10:00:01\",\"text\":\"we land at noon\"}\n",
            ),
            (
                "screen.jsonl",
                header("analyzed")
                    + "{\"timestamp\":1,\"content\":{\"text\":\"gate 12 boarding\"}}\n",
            ),
            (
                "side_screen.jsonl",
                header("analyzed")
                    + "{\"timestamp\":1,\"analysis\":{\"visual_description\":\"a map of a harbor\"}}\n",
            ),
        ]);
        assert_eq!(
            preview(&journal, &["audio.flac"]),
            says(OriginalSays::Heard, "we land at noon")
        );
        assert_eq!(
            preview(&journal, &["screen.webm"]),
            says(OriginalSays::Shown, "gate 12 boarding")
        );
        assert_eq!(
            preview(&journal, &["side_screen.webm"]),
            says(OriginalSays::Described, "a map of a harbor")
        );
        assert_eq!(
            preview(&journal, &["screen.webm", "audio.flac"]),
            says(OriginalSays::Heard, "we land at noon")
        );
        // Text read from the whole segment could be from the other screen.
        let talents = journal
            .path()
            .join("chronicle/20260805/watch/100000_300/talents");
        fs::create_dir_all(&talents).unwrap();
        fs::write(talents.join("screen_text.md"), "gate 12 boarding\n").unwrap();
        assert_eq!(
            preview(&journal, &["side_screen.webm"]),
            says(OriginalSays::Described, "a map of a harbor")
        );
    }

    #[test]
    fn silence_is_told_from_not_read_and_from_unreadable() {
        let journal = segment(&[
            ("quiet.jsonl", header("empty")),
            ("failed.jsonl", header("failed")),
            ("torn.jsonl", header("analyzed") + "{\"start\":\"10:0"),
            ("still_screen.jsonl", header("analyzed")),
            (
                "long.jsonl",
                header("analyzed") + &" ".repeat(MAX_PREVIEW_READ_BYTES),
            ),
        ]);
        for (name, expected) in [
            ("quiet.flac", OriginalSays::NothingHeard),
            ("still_screen.webm", OriginalSays::NothingShown),
            ("waiting.flac", OriginalSays::NotRead),
            ("failed.flac", OriginalSays::Unreadable),
            ("torn.flac", OriginalSays::Unreadable),
            ("long.flac", OriginalSays::Unreadable),
        ] {
            let found = preview(&journal, &[name]);
            assert_eq!((found.says, found.text), (expected, None), "{name}");
        }
        // "nothing was heard" would be untrue of speech that was left out.
        fs::write(
            journal
                .path()
                .join("chronicle/20260805/watch/100000_300/others.jsonl"),
            header("empty").replace("\"handler\"", "\"owner_voice_filter\":true,\"handler\""),
        )
        .unwrap();
        assert_eq!(
            preview(&journal, &["others.flac"]).says,
            OriginalSays::Private
        );
        // One quiet recording doesn't answer for another that couldn't be read.
        assert_eq!(
            preview(&journal, &["quiet.flac", "failed.flac"]).says,
            OriginalSays::Unreadable
        );
    }

    #[test]
    fn a_private_photo_gives_no_words() {
        let journal = tempfile::tempdir().unwrap();
        let dir = journal.path().join("chronicle/20260805/photos/100000_300");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("library_photo_result.json"),
            r#"{"status":"left_out"}"#,
        )
        .unwrap();
        fs::write(dir.join("photo.jpg"), "still").unwrap();
        fs::write(
            dir.join("photo.jsonl"),
            header("analyzed") + "{\"text\":\"a birthday table\"}\n",
        )
        .unwrap();
        let found = original_preview(
            journal.path(),
            "20260805",
            "photos",
            "100000_300",
            &["photo.jpg".to_owned()],
        );
        assert_eq!((found.says, found.text), (OriginalSays::Private, None));
    }
}
