// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use solstone_core_processing_record::{MediaKind, media_kind};

#[derive(Default)]
pub(crate) struct SegmentMedia {
    pub(crate) audio_file: Option<String>,
    pub(crate) video_files: BTreeMap<String, String>,
    pub(crate) image_files: BTreeMap<String, String>,
    pub(crate) media_sizes: BTreeMap<String, u64>,
    pub(crate) has_raw_present: BTreeMap<String, bool>,
    pub(crate) has_raw_reference: BTreeMap<String, bool>,
    pub(crate) has_raw_file: BTreeMap<String, bool>,
    pub(crate) missing_referenced_files: BTreeMap<String, BTreeSet<String>>,
    counted: BTreeSet<PathBuf>,
}

pub(crate) use solstone_core_processing_record::media::independent_recording;

pub(crate) fn has_independent_recording(dir: &Path) -> bool {
    fs::read_dir(dir).is_ok_and(|mut entries| {
        entries.any(|e| {
            e.is_ok_and(|e| {
                independent_recording(&e.path()) && e.file_type().is_ok_and(|ty| ty.is_file())
            })
        })
    })
}

pub(crate) fn discover(
    root: &Path,
    stream: &str,
    dir: &Path,
    markdown_only: bool,
    unclaimed_images: &BTreeSet<String>,
) -> SegmentMedia {
    let mut media = SegmentMedia {
        media_sizes: BTreeMap::from([("audio".into(), 0), ("screen".into(), 0)]),
        has_raw_present: BTreeMap::from([("audio".into(), false), ("screen".into(), false)]),
        has_raw_reference: BTreeMap::from([("audio".into(), false), ("screen".into(), false)]),
        has_raw_file: BTreeMap::from([("audio".into(), false), ("screen".into(), false)]),
        ..Default::default()
    };
    if markdown_only {
        return media;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return media;
    };
    let private_still = dir
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == solstone_core_segment::PHOTOS_SOURCE)
        && solstone_core_segment::photo_observation::library_photo_is_private(dir);
    // A photo's own picture is shown as the photo it is. Counted as a screen, it
    // would leave one waiting for a reading that never comes.
    let is_photo = imported_photo_stream(root, stream);
    let is_email = dir
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .is_some_and(solstone_core_format::content::segment_items::attachment_stream);
    for entry in entries.flatten() {
        let path = entry.path();
        if (private_still && !independent_recording(&path)) || !path.is_file() {
            continue;
        }
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|name| {
                solstone_core_segment::photo_observation::is_library_photo_original_filename(name)
                    || solstone_core_segment::photo_observation::is_retained_original_filename(name)
            })
        {
            continue;
        }
        if is_email
            && path.file_name().and_then(|n| n.to_str()).is_some_and(
                solstone_core_format::content::segment_items::is_raw_attachment_name_ci,
            )
        {
            continue;
        }
        if is_photo
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(is_imported_image_original)
        {
            continue;
        }
        if let Some(modality) = modality(&path, unclaimed_images) {
            media.has_raw_present.insert(modality.into(), true);
            media.count(modality, &path);
        }
    }
    media
}

impl SegmentMedia {
    pub(crate) fn register_image_url(&mut self, day: &str, stream: &str, key: &str, raw: &str) {
        self.image_files
            .insert(raw.into(), url(day, stream, key, raw));
    }
    pub(crate) fn register_imported_image(
        &mut self,
        day: &str,
        stream: &str,
        key: &str,
        dir: &Path,
        raw: &str,
    ) -> bool {
        let path = dir.join(raw);
        if !path.is_file() {
            return false;
        }
        self.has_raw_present.insert("image".into(), true);
        self.has_raw_reference.insert("image".into(), true);
        self.has_raw_file.insert("image".into(), true);
        self.image_files
            .insert(raw.into(), url(day, stream, key, raw));
        self.count("image", &path);
        true
    }
    pub(crate) fn register_audio(
        &mut self,
        day: &str,
        stream: &str,
        key: &str,
        dir: &Path,
        raw: &str,
    ) {
        if !is_audio(raw) {
            return;
        }
        self.has_raw_reference.insert("audio".into(), true);
        let path = dir.join(raw);
        if !path.is_file() {
            self.missing_referenced_files
                .entry("audio".into())
                .or_default()
                .insert(raw.to_owned());
            return;
        }
        self.has_raw_present.insert("audio".into(), true);
        self.has_raw_file.insert("audio".into(), true);
        self.audio_file = Some(url(day, stream, key, raw));
        self.count("audio", &path);
    }
    pub(crate) fn register_screen(
        &mut self,
        day: &str,
        stream: &str,
        key: &str,
        dir: &Path,
        raw: &str,
        source_file: &str,
    ) -> Option<&'static str> {
        let kind = screen_kind(raw)?;
        self.has_raw_reference.insert("screen".into(), true);
        let path = dir.join(raw);
        if !path.is_file() {
            self.missing_referenced_files
                .entry("screen".into())
                .or_default()
                .insert(raw.to_owned());
            return None;
        }
        self.has_raw_present.insert("screen".into(), true);
        self.has_raw_file.insert("screen".into(), true);
        let value = url(day, stream, key, raw);
        if kind == "video" {
            self.video_files.insert(source_file.into(), value);
        } else {
            self.image_files.insert(raw.into(), value);
        }
        self.count("screen", &path);
        Some(kind)
    }
    pub(crate) fn purged(&self, modality: &str) -> bool {
        self.has_raw_reference[modality] && !self.has_raw_file[modality]
    }
    pub(crate) fn media_removal(
        &self,
        locale: &str,
        journal_root: &Path,
        segment_rel: &str,
        dir: &Path,
    ) -> crate::media_removal::MediaRemoval {
        let purged = BTreeMap::from([
            ("audio".to_owned(), self.purged("audio")),
            ("screen".to_owned(), self.purged("screen")),
        ]);
        let in_trash = |name: &str| {
            solstone_core_retention::original_trash::in_trash(journal_root, segment_rel, name)
        };
        crate::media_removal::compute_media_removal(
            locale,
            dir,
            &purged,
            &self.missing_referenced_files,
            &in_trash,
        )
    }
    fn count(&mut self, modality: &str, path: &Path) {
        let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if self.counted.insert(resolved) {
            *self.media_sizes.entry(modality.into()).or_default() +=
                path.metadata().map(|metadata| metadata.len()).unwrap_or(0);
        }
    }
}

/// Whether each segment of a stream is one picture, brought in or sent by a
/// photo library.
pub(crate) fn imported_photo_stream(root: &Path, stream: &str) -> bool {
    stream == "import.image"
        || stream == solstone_core_segment::PHOTOS_SOURCE
        || solstone_core_segment::is_photos_stream(root, stream)
}

pub(crate) fn is_imported_image_original(name: &str) -> bool {
    name.starts_with("original.")
        && !name.ends_with(".lock")
        && name.rsplit('.').next().and_then(media_kind) == Some(MediaKind::Image)
}

pub(crate) fn holds_obsidian_notes(
    root: &Path,
    stream: &str,
) -> Result<bool, solstone_core_segment::SegmentError> {
    Ok(
        match solstone_core_segment::bound_stream_source(root, stream)? {
            Some(source) => source == solstone_core_format::obsidian::OBSIDIAN_SOURCE,
            // Archive merges keep the named segments without the original registry.
            None => solstone_core_format::obsidian::is_obsidian_stream_name(stream),
        },
    )
}

pub(crate) fn markdown_only(
    root: &Path,
    dir: &Path,
    stream: &str,
) -> Result<bool, solstone_core_segment::SegmentError> {
    if !stream.starts_with("import.") && !holds_obsidian_notes(root, stream)? {
        return Ok(false);
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(false);
    };
    let names = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<Vec<_>>();
    Ok(names
        .iter()
        .any(|name| solstone_core_format::content::markdown_transcript_name(name))
        && !names.iter().any(|name| {
            name.ends_with("audio.jsonl")
                || name.ends_with("screen.jsonl")
                || name.ends_with("_transcript.jsonl")
        }))
}
pub(crate) fn markdown_files(dir: &Path) -> Vec<PathBuf> {
    let mut values = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        solstone_core_format::content::markdown_transcript_name(name)
                    })
        })
        .collect::<Vec<_>>();
    values.sort();
    values
}
pub(crate) fn audio_url(day: &str, stream: &str, key: &str, raw: &str) -> String {
    url(day, stream, key, raw)
}
pub(crate) fn url(day: &str, stream: &str, key: &str, raw: &str) -> String {
    format!(
        "/app/transcripts/api/serve_file/{}/{raw}",
        segment_rel(day, stream, key)
    )
}
/// A segment's path under `chronicle/`. A direct-layout segment sits under its
/// day, and its stream is the `_default` sentinel, never a folder.
pub(crate) fn segment_rel(day: &str, stream: &str, key: &str) -> String {
    if stream == solstone_core_journal_io::DEFAULT_STREAM {
        format!("{day}/{key}")
    } else {
        format!("{day}/{stream}/{key}")
    }
}

pub(crate) fn physical_segment_dir(
    journal_root: &Path,
    day: &str,
    stream: &str,
    key: &str,
) -> PathBuf {
    solstone_core_segment::stream_segment_dir(journal_root, day, stream, key)
}

pub(crate) fn modality(path: &Path, unclaimed_images: &BTreeSet<String>) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?;
    match media_kind(extension)? {
        MediaKind::Audio => Some("audio"),
        MediaKind::Video => Some("screen"),
        MediaKind::Image => {
            let name = path.file_name()?.to_str()?;
            if unclaimed_images.contains(name) {
                None
            } else {
                Some("screen")
            }
        }
    }
}
fn is_audio(raw: &str) -> bool {
    raw.rsplit('.').next().and_then(media_kind) == Some(MediaKind::Audio)
}
fn screen_kind(raw: &str) -> Option<&'static str> {
    match media_kind(raw.rsplit('.').next()?)? {
        MediaKind::Video => Some("video"),
        MediaKind::Image => Some("image"),
        MediaKind::Audio => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_retention::layout;

    #[test]
    fn transcript_folder_resolves_the_selected_audio_source() {
        let root = tempfile::tempdir().unwrap();
        for stream in [solstone_core_journal_io::DEFAULT_STREAM, "field.audio"] {
            let dir = physical_segment_dir(root.path(), "20260805", stream, "070000_17");
            fs::create_dir_all(dir.join("talents")).unwrap();
            for source in ["mic_audio", "system_audio"] {
                fs::write(dir.join(format!("{source}.jsonl")), "").unwrap();
            }
            let binding = || solstone_core_transcripts::speaker_label_source(&dir);
            assert_eq!(binding(), (None, true));
            for source in ["mic_audio", "system_audio"] {
                fs::write(
                    dir.join("talents/speaker_labels.json"),
                    serde_json::json!({"source": source}).to_string(),
                )
                .unwrap();
                assert_eq!(binding(), (Some(source.to_owned()), false));
            }
        }
    }

    #[test]
    fn path_builders_agree_with_retention_layout() {
        let day = "20260805";
        let key = "070000_17";
        let named_stream = "field.audio";
        let default_stream = solstone_core_journal_io::DEFAULT_STREAM;
        let root = Path::new("/mock/journal");

        // Direct stream agreement
        let direct_rel = format!("chronicle/{}", segment_rel(day, default_stream, key));
        assert_eq!(direct_rel, layout::segment_rel(day, default_stream, key));
        assert_eq!(
            physical_segment_dir(root, day, default_stream, key),
            root.join(layout::segment_rel(day, default_stream, key))
        );

        // Named stream agreement
        let named_rel = format!("chronicle/{}", segment_rel(day, named_stream, key));
        assert_eq!(named_rel, layout::segment_rel(day, named_stream, key));
        assert_eq!(
            physical_segment_dir(root, day, named_stream, key),
            root.join(layout::segment_rel(day, named_stream, key))
        );
    }

    #[test]
    fn discover_ignores_a_posts_unread_picture() {
        let tmp = tempfile::tempdir().unwrap();
        let stream = format!("import.bluesky.{}", "a".repeat(64));
        let seg = tmp
            .path()
            .join("chronicle")
            .join("20261206")
            .join(&stream)
            .join("101600_0");
        fs::create_dir_all(&seg).unwrap();
        let raw = format!("att_{}.jpg", "12".repeat(32));
        fs::write(seg.join(&raw), b"jpeg").unwrap();
        let video = format!("social_{}_screen.mp4", "34".repeat(32));
        fs::write(seg.join(&video), b"video").unwrap();
        for unclaimed in [BTreeSet::new(), BTreeSet::from([raw])] {
            let media = discover(tmp.path(), &stream, &seg, false, &unclaimed);
            // Only the video counts.
            assert_eq!(
                media.media_sizes,
                BTreeMap::from([("audio".to_owned(), 0), ("screen".to_owned(), 5)]),
                "{unclaimed:?}"
            );
            assert!(media.has_raw_present["screen"]);
        }
        fs::remove_file(seg.join(&video)).unwrap();
        let media = discover(tmp.path(), &stream, &seg, false, &BTreeSet::new());
        assert!(!media.has_raw_present["screen"]);
    }

    #[test]
    fn discover_ignores_raw_email_attachments_case_insensitively() {
        let tmp = tempfile::tempdir().unwrap();
        let seg = tmp.path().join("chronicle/20261206/import.email/101600_0");
        fs::create_dir_all(&seg).unwrap();
        let id_lower = "12".repeat(32);
        let id_upper = "34".repeat(32);
        let lower = format!("att_{id_lower}.jpg");
        let upper = format!("ATT_{id_upper}.JPG");
        fs::write(seg.join(&lower), b"jpeg").unwrap();
        fs::write(seg.join(&upper), b"jpeg").unwrap();
        let unclaimed = BTreeSet::from([lower, upper]);
        let media = discover(tmp.path(), "import.email", &seg, false, &unclaimed);
        assert!(media.image_files.is_empty());
        assert!(!media.has_raw_present.get("image").copied().unwrap_or(false));
        assert_eq!(media.media_sizes.get("image").copied().unwrap_or(0), 0);
    }
}
