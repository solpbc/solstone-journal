// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One Markdown document and the original files referenced from it.
//! Manifest paths are logical names only. Disk names and URLs use entry numbers.
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::ops::Range;
use std::path::Path;

use pulldown_cmark::{Event, Parser, Tag};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

pub const EXTENSION: &str = "solnote";
pub(crate) const MAX_BYTES: usize = 128 * 1024 * 1024;
const MAX_MANIFEST: usize = 1024 * 1024;
const MAX_BODY: usize = 4 * 1024 * 1024;
const MAX_FILES: usize = 256;
const DIRECTORY: &str = "note-assets";
const INVALID: &str = "the shared note is incomplete or has an unsupported attachment link";

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: String,
    size: usize,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    body: String,
    files: Vec<Entry>,
}

pub(crate) struct Note {
    manifest: Manifest,
    ranges: Vec<Range<usize>>,
    body: String,
    references: Vec<Reference>,
}

struct Reference {
    span: Range<usize>,
    index: usize,
    label: String,
    inline: bool,
}

fn safe_leaf(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && !s.contains(['/', '\\', ':', '?', '#', '%'])
        && !s.chars().any(char::is_control)
}

impl Note {
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() > MAX_BYTES || bytes.get(..8) != Some(b"SOLNOTE1") {
            return Err(INVALID);
        }
        let length =
            u32::from_be_bytes(bytes.get(8..12).ok_or(INVALID)?.try_into().unwrap()) as usize;
        if length > MAX_MANIFEST {
            return Err(INVALID);
        }
        let mut at = 12 + length;
        let manifest: Manifest =
            serde_json::from_slice(bytes.get(12..at).ok_or(INVALID)?).map_err(|_| INVALID)?;
        if !(2..=MAX_FILES).contains(&manifest.files.len())
            || !safe_leaf(&manifest.body)
            || !Path::new(&manifest.body)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            || manifest.files[0].path != manifest.body
            || manifest.files[0].size > MAX_BODY
        {
            return Err(INVALID);
        }
        let mut ranges = Vec::new();
        let mut unique = HashSet::new();
        let mut indexes = HashMap::new();
        for (i, entry) in manifest.files.iter().enumerate() {
            let end = at.checked_add(entry.size).ok_or(INVALID)?;
            if end > bytes.len() || entry.size == 0 || entry.path.len() > 1024 {
                return Err(INVALID);
            }
            if i > 0 {
                if !entry
                    .path
                    .strip_prefix("Attachments/")
                    .is_some_and(safe_leaf)
                    || !unique.insert(entry.path.nfc().collect::<String>().to_lowercase())
                    || (i > 1 && entry.path <= manifest.files[i - 1].path)
                {
                    return Err(INVALID);
                }
                indexes.insert(entry.path.as_str(), i);
            }
            ranges.push(at..end);
            at = end;
        }
        if at != bytes.len() {
            return Err(INVALID);
        }
        let body = std::str::from_utf8(&bytes[ranges[0].clone()])
            .map_err(|_| INVALID)?
            .to_owned();
        let mut references = Vec::new();
        let mut used = HashSet::new();
        let mut events = Parser::new(&body).into_offset_iter();
        while let Some((event, span)) = events.next() {
            let (dest, image) = match event {
                Event::Start(Tag::Link { dest_url, .. }) => (dest_url, false),
                Event::Start(Tag::Image { dest_url, .. }) => (dest_url, true),
                // A raw HTML resource has no Markdown attachment relationship.
                Event::Html(_) | Event::InlineHtml(_) => return Err(INVALID),
                _ => continue,
            };
            if dest.starts_with('#')
                || dest.starts_with("https://")
                || dest.starts_with("http://")
                || dest.starts_with("mailto:")
            {
                if image {
                    return Err(INVALID);
                }
                continue;
            }
            let path = percent_encoding::percent_decode_str(&dest)
                .decode_utf8()
                .map_err(|_| INVALID)?;
            let index = *indexes.get(path.as_ref()).ok_or(INVALID)?;
            let mut label = String::new();
            for (child, _) in events.by_ref() {
                match child {
                    Event::End(pulldown_cmark::TagEnd::Link | pulldown_cmark::TagEnd::Image) => {
                        break;
                    }
                    Event::Text(text) | Event::Code(text) => label.push_str(&text),
                    Event::SoftBreak | Event::HardBreak => label.push(' '),
                    Event::Start(Tag::Image { .. } | Tag::Link { .. })
                    | Event::Html(_)
                    | Event::InlineHtml(_) => return Err(INVALID),
                    _ => {}
                }
            }
            if label.is_empty() {
                label.push_str(path.rsplit('/').next().unwrap_or(&path));
            }
            used.insert(index);
            if references.len() >= 8192 {
                return Err(INVALID);
            }
            references.push(Reference {
                span,
                index,
                label,
                inline: image && raster_mime(&bytes[ranges[index].clone()]).is_some(),
            });
        }
        if used.len() != indexes.len() {
            return Err(INVALID);
        }
        Ok(Self {
            manifest,
            ranges,
            body,
            references,
        })
    }

    pub(crate) fn title(&self) -> &str {
        Path::new(&self.manifest.body)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&self.manifest.body)
    }

    /// Import history shows readable note text and attachment labels in the collapsed row.
    pub(crate) fn preview(&self, limit: usize) -> String {
        let mut text = String::new();
        let mut remaining = limit;
        for event in Parser::new(&self.body) {
            let (Event::Text(part) | Event::Code(part)) = event else {
                continue;
            };
            for word in part.split_whitespace() {
                if !text.is_empty() && remaining > 0 {
                    text.push(' ');
                    remaining -= 1;
                }
                for ch in word.chars() {
                    if remaining == 0 {
                        return text;
                    }
                    text.push(ch);
                    remaining -= 1;
                }
            }
        }
        text
    }

    pub(crate) fn render(&self, day: &str, key: &str) -> String {
        let mut out = String::new();
        let mut cursor = 0;
        for r in &self.references {
            out.push_str(&self.body[cursor..r.span.start]);
            let url = format!("/app/import/api/note-asset/{day}/{key}/{}", r.index);
            let mut label = String::with_capacity(r.label.len());
            for c in r.label.chars() {
                if c.is_ascii_punctuation() {
                    label.push('\\');
                }
                label.push(c);
            }
            if r.inline {
                out.push_str(&format!("[![{label}]({url})]({url})"));
            } else {
                out.push_str(&format!("[{label}]({url})"));
            }
            cursor = r.span.end;
        }
        out.push_str(&self.body[cursor..]);
        out
    }

    /// The caller holds the document segment's publication guard. Publish the
    /// logical names and all their bytes together, before publishing its transcript.
    pub(crate) fn install(&self, segment: &Path, bytes: &[u8]) -> io::Result<()> {
        let dest = segment.join(DIRECTORY);
        let manifest = serde_json::to_vec(&self.manifest)?;
        if dest.try_exists()? {
            // A published directory is immutable under this document's claim. A
            // retry must verify that all previously installed bytes are still there.
            let matches = |name: &str, expected: &[u8]| -> io::Result<bool> {
                let mut file = crate::nofollow_open::open_descendant_regular(&dest, name)?;
                if file.metadata()?.len() != expected.len() as u64 {
                    return Ok(false);
                }
                let mut buffer = [0; 8192];
                for chunk in expected.chunks(buffer.len()) {
                    file.read_exact(&mut buffer[..chunk.len()])?;
                    if &buffer[..chunk.len()] != chunk {
                        return Ok(false);
                    }
                }
                Ok(true)
            };
            if !matches("manifest.json", &manifest)? {
                return Err(io::Error::other(INVALID));
            }
            for (index, range) in self.ranges.iter().enumerate() {
                if !matches(&index.to_string(), &bytes[range.clone()])? {
                    return Err(io::Error::other(INVALID));
                }
            }
            return Ok(());
        }
        let temp = tempfile::Builder::new()
            .prefix(".note-")
            .tempdir_in(segment)?;
        let write = |name: &str, data: &[u8]| {
            solstone_core_journal_io::atomic_replace(
                temp.path().join(name),
                data,
                solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
            )
            .map_err(io::Error::other)
        };
        for (index, range) in self.ranges.iter().enumerate() {
            write(&index.to_string(), &bytes[range.clone()])?;
        }
        write("manifest.json", &manifest)?;
        fs::rename(temp.path(), dest)?;
        let parent = segment.parent().ok_or_else(|| io::Error::other(INVALID))?;
        let key = segment
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| io::Error::other(INVALID))?;
        solstone_core_journal_io::sync_dir(parent, key).map_err(io::Error::other)
    }
}

fn raster_mime(bytes: &[u8]) -> Option<&'static str> {
    match image::guess_format(bytes).ok()? {
        image::ImageFormat::Png => Some("image/png"),
        image::ImageFormat::Jpeg => Some("image/jpeg"),
        image::ImageFormat::Gif => Some("image/gif"),
        image::ImageFormat::WebP => Some("image/webp"),
        _ => None,
    }
}

pub struct Asset {
    pub file: File,
    pub length: usize,
    pub name: String,
    pub inline_mime: Option<&'static str>,
}

/// Open a numbered asset only from a live document segment. All opens walk
/// descriptor-bound, no-follow descendants, including the manifest and body.
pub fn open_asset(journal: &Path, day: &str, key: &str, index: usize) -> Option<Asset> {
    use crate::nofollow_open::open_descendant_regular;
    use std::io::{Seek, SeekFrom};
    if !key
        .strip_suffix("_0")
        .is_some_and(|time| time.len() == 6 && time.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let segment =
        solstone_core_segment::SegmentDir::resolve(journal, day, key, "import.document").ok()?;
    if index == 0
        || index >= MAX_FILES
        || solstone_core_segment::owner_deleted(segment.path()).ok()?
    {
        return None;
    }
    let rel = format!("chronicle/{day}/import.document/{key}");
    open_descendant_regular(journal, &format!("{rel}/document_transcript.md")).ok()?;
    let dir = format!("{rel}/{DIRECTORY}");
    let mut json = Vec::new();
    open_descendant_regular(journal, &format!("{dir}/manifest.json"))
        .ok()?
        .take(MAX_MANIFEST as u64 + 1)
        .read_to_end(&mut json)
        .ok()?;
    if json.len() > MAX_MANIFEST {
        return None;
    }
    let info: Manifest = serde_json::from_slice(&json).ok()?;
    let entry = info.files.get(index)?;
    let name = entry.path.strip_prefix("Attachments/")?.to_owned();
    if !safe_leaf(&name) || entry.size > MAX_BYTES {
        return None;
    }
    let mut file = open_descendant_regular(journal, &format!("{dir}/{index}")).ok()?;
    if file.metadata().ok()?.len() != entry.size as u64 {
        return None;
    }
    let mut prefix = [0; 16];
    let n = entry.size.min(prefix.len());
    file.read_exact(&mut prefix[..n]).ok()?;
    file.seek(SeekFrom::Start(0)).ok()?;
    let inline_mime =
        if name.to_ascii_lowercase().ends_with(".pdf") && prefix[..n].starts_with(b"%PDF-") {
            Some("application/pdf")
        } else {
            raster_mime(&prefix[..n])
        };
    Some(Asset {
        file,
        length: entry.size,
        name,
        inline_mime,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn package(body: &str, assets: &[(&str, &[u8])]) -> Vec<u8> {
        let mut files = vec![json!({"path":"Note.md","size":body.len()})];
        for (path, bytes) in assets {
            files.push(json!({"path":path,"size":bytes.len()}));
        }
        let manifest = json!({"body":"Note.md", "files":files}).to_string();
        let mut bytes = b"SOLNOTE1".to_vec();
        bytes.extend((manifest.len() as u32).to_be_bytes());
        bytes.extend(manifest.bytes());
        bytes.extend(body.bytes());
        for (_, asset) in assets {
            bytes.extend(*asset);
        }
        bytes
    }

    #[test]
    fn renders_each_placement_and_keeps_original_names_and_bytes() {
        let body = "# Note\n\nbefore ![Sketch](Attachments/a%20b.png) between [original][s] after\n\n[s]: Attachments/a%20b.png\n";
        let png = b"\x89PNG\r\n\x1a\n1234";
        let bytes = package(body, &[("Attachments/a b.png", png)]);
        let note = Note::parse(&bytes).unwrap();
        let rendered = note.render("20261201", "123456_0");
        let route = "/app/import/api/note-asset/20261201/123456_0/1";
        assert!(rendered.contains(&format!(
            "before [![Sketch]({route})]({route}) between [original]({route}) after"
        )));
        assert_eq!(
            note.preview(200),
            "Note before Sketch between original after"
        );
        assert_eq!(note.preview(4), "Note");
        assert_eq!(note.body, body);
        assert_eq!(&bytes[note.ranges[1].clone()], png);
    }

    #[test]
    fn rejects_missing_unrelated_truncated_and_ambiguous_files() {
        let link = "[open](Attachments/a.png)";
        for bad in [
            package(link, &[("Attachments/b.png", b"b")]),
            package(
                link,
                &[("Attachments/a.png", b"a"), ("Attachments/b.png", b"b")],
            ),
            package(
                link,
                &[("Attachments/a.png", b"a"), ("Attachments/a.png", b"b")],
            ),
            package(
                link,
                &[("Attachments/A.png", b"a"), ("Attachments/a.png", b"b")],
            ),
            package(
                "[open](Attachments/../a.png)",
                &[("Attachments/../a.png", b"a")],
            ),
            package("[open](file:///a.png)", &[("Attachments/a.png", b"a")]),
            package(
                "`[open](Attachments/a.png)`",
                &[("Attachments/a.png", b"a")],
            ),
            package(link, &[]),
        ] {
            assert!(Note::parse(&bad).is_err());
        }
        let mut bad = package(link, &[("Attachments/a.png", b"a")]);
        bad.pop();
        assert!(Note::parse(&bad).is_err());
        bad.extend(b"ab");
        assert!(Note::parse(&bad).is_err());
        bad[8..12].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(Note::parse(&bad).is_err());
    }

    #[test]
    fn published_asset_requires_a_live_segment_and_downloads_active_content() {
        let temp = tempfile::tempdir().unwrap();
        let day = "20261201";
        let key = "123456_0";
        let segment = temp
            .path()
            .join(format!("chronicle/{day}/import.document/{key}"));
        fs::create_dir_all(&segment).unwrap();
        let body = "[read](Attachments/letter.html) ![sketch](Attachments/sketch.pdf)";
        let original = b"<html>letter</html>";
        let pdf = include_bytes!("../../../fixtures/pdf_corpus/text.pdf");
        let bytes = package(
            body,
            &[
                ("Attachments/letter.html", original),
                ("Attachments/sketch.pdf", pdf),
            ],
        );
        let note = Note::parse(&bytes).unwrap();
        note.install(&segment, &bytes).unwrap();
        assert!(open_asset(temp.path(), day, key, 1).is_none());
        fs::write(
            segment.join("document_transcript.md"),
            note.render(day, key),
        )
        .unwrap();
        let mut asset = open_asset(temp.path(), day, key, 1).unwrap();
        assert_eq!(asset.inline_mime, None);
        assert_eq!(asset.name, "letter.html");
        let mut actual = Vec::new();
        asset.file.read_to_end(&mut actual).unwrap();
        assert_eq!(actual, original);
        assert!(open_asset(temp.path(), day, key, 0).is_none());
        assert_eq!(
            open_asset(temp.path(), day, key, 2).unwrap().inline_mime,
            Some("application/pdf")
        );
        assert!(open_asset(temp.path(), day, key, 3).is_none());
        fs::write(segment.join("tombstone.json"), "{}").unwrap();
        assert!(open_asset(temp.path(), day, key, 1).is_none());
    }
}
