// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded reader for an Apple Notes import archive (`solstone.apple_notes.export.v1`).
//!
//! Only safe, relative archive entries referenced by the manifest are read, with
//! strict per-entry and aggregate expanded-byte caps so malformed or hostile
//! archives fail closed without exhausting memory or disk.

use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use jiff::Timestamp;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use solstone_core_format::stored_markdown::Document;
use zip::ZipArchive;

/// Archive manifest schema identifier.
pub const SCHEMA_V1: &str = "solstone.apple_notes.export.v1";

/// Required root manifest entry inside an Apple Notes import ZIP.
pub const MANIFEST_ENTRY: &str = "solstone-apple-notes.json";

/// Archive upload ceiling (2 GiB, matching Evernote exports).
pub const MAX_EXPORT_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// Maximum manifest JSON bytes read into memory.
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024 * 1024;

/// Maximum UTF-8 bytes per note body.
pub const MAX_NOTE_BYTES: u64 = 4 * 1024 * 1024;

/// Maximum decoded bytes per inline image (25 MiB, matching Evernote resources).
pub const MAX_IMAGE_BYTES: usize = 25 * 1024 * 1024;

/// Maximum number of notes admitted from one archive.
pub const MAX_NOTES: usize = 100_000;

/// Maximum cumulative image references admitted across one archive.
pub const MAX_IMAGES_PER_ARCHIVE: usize = 50_000;

/// Maximum cumulative expanded bytes read across all manifest, note, and image entries.
pub const MAX_TOTAL_EXPANDED_BYTES: u64 = 4 * 1024 * 1024 * 1024;

const ZIP_LOCAL_MAGIC: [u8; 4] = [b'P', b'K', 3, 4];

const IMAGE_MIMES: &[&str] = &[
    "image/gif",
    "image/jpeg",
    "image/jpg",
    "image/png",
    "image/webp",
];

#[derive(Debug, Deserialize)]
struct SchemaProbe {
    schema: String,
}

#[derive(Debug, Deserialize)]
struct ExportManifest {
    schema: String,
    #[serde(default)]
    exported_at: Option<String>,
    #[serde(default)]
    locked_skipped: u64,
    #[serde(default)]
    degraded_plaintext: u64,
    #[serde(default)]
    notes: Vec<ManifestNote>,
}

#[derive(Debug, Deserialize)]
struct ManifestNote {
    id: String,
    #[serde(default)]
    account: String,
    #[serde(default)]
    folder: Vec<String>,
    #[serde(default)]
    title: String,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    modified_at: Option<String>,
    body_path: String,
    #[serde(default)]
    degraded_plaintext: bool,
    #[serde(default)]
    images: Vec<ManifestImage>,
}

#[derive(Debug, Deserialize)]
struct ManifestImage {
    file_name: String,
    path: String,
    #[serde(default)]
    mime_type: String,
}

/// An inline image carried alongside a note.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeldImage {
    pub file_name: String,
    pub sha256: String,
    pub bytes: Vec<u8>,
}

/// One parsed note ready for deduplication and placement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedNote {
    pub source_id: String,
    pub account: String,
    pub folder: Vec<String>,
    pub title: String,
    pub created: Option<Timestamp>,
    pub modified: Option<Timestamp>,
    pub rendered: String,
    pub rendered_doc: Document,
    pub content_hash: String,
    pub degraded_plaintext: bool,
    pub images: Vec<HeldImage>,
}

/// Parsed archive contents.
#[derive(Debug)]
pub struct ParsedExport {
    pub exported_at: Option<Timestamp>,
    pub locked_skipped: u64,
    pub degraded_plaintext: u64,
    pub notes: Vec<ParsedNote>,
}

/// Outcome of reading a candidate Apple Notes archive.
#[derive(Debug)]
pub enum ReadExport {
    NotExport,
    Export(ParsedExport),
}

/// Fast check whether `path` is a valid Apple Notes import ZIP carrying the v1 manifest schema.
#[must_use]
pub fn claims_path(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || meta.len() < 22 || meta.len() > MAX_EXPORT_BYTES {
        return false;
    }
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut magic = [0_u8; 4];
    if file.read_exact(&mut magic).is_err() || magic != ZIP_LOCAL_MAGIC {
        return false;
    }
    let Ok(file) = File::open(path) else {
        return false;
    };
    let Ok(mut archive) = ZipArchive::new(file) else {
        return false;
    };
    let Ok(entry) = archive.by_name(MANIFEST_ENTRY) else {
        return false;
    };
    if entry.size() > MAX_MANIFEST_BYTES {
        return false;
    }
    let mut bytes = Vec::new();
    let limit = MAX_MANIFEST_BYTES.saturating_add(1);
    if entry.take(limit).read_to_end(&mut bytes).is_err() {
        return false;
    }
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_MANIFEST_BYTES {
        return false;
    }
    serde_json::from_slice::<SchemaProbe>(&bytes).is_ok_and(|probe| probe.schema == SCHEMA_V1)
}

/// Read and validate an Apple Notes import ZIP from disk (including inline image bytes).
pub fn read_export(path: &Path) -> Result<ReadExport, String> {
    read_export_with_options(path, true)
}

/// Read and validate an Apple Notes import ZIP from disk, optionally skipping image byte reads
/// (used by lightweight preview sizing).
pub fn read_export_with_options(path: &Path, read_images: bool) -> Result<ReadExport, String> {
    let meta = std::fs::metadata(path).map_err(|error| error.to_string())?;
    if !meta.is_file() {
        return Ok(ReadExport::NotExport);
    }
    if meta.len() > MAX_EXPORT_BYTES {
        return Err("this Apple Notes import is over 2 GB.".to_owned());
    }
    let file = File::open(path).map_err(|error| error.to_string())?;
    let mut archive = match ZipArchive::new(file) {
        Ok(archive) => archive,
        Err(_) => return Ok(ReadExport::NotExport),
    };

    let mut total_expanded = 0_u64;
    let manifest_bytes = match read_entry_bounded(
        &mut archive,
        MANIFEST_ENTRY,
        MAX_MANIFEST_BYTES,
        &mut total_expanded,
    ) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Ok(ReadExport::NotExport),
        Err(error) => return Err(error),
    };

    let manifest: ExportManifest = match serde_json::from_slice(&manifest_bytes) {
        Ok(manifest) => manifest,
        Err(_) => return Ok(ReadExport::NotExport),
    };
    if manifest.schema != SCHEMA_V1 {
        return Ok(ReadExport::NotExport);
    }
    if manifest.notes.len() > MAX_NOTES {
        return Err(
            "this Apple Notes import has more notes than your journal can take at once.".to_owned(),
        );
    }

    let exported_at = manifest.exported_at.as_deref().and_then(parse_timestamp);

    let mut notes = Vec::with_capacity(manifest.notes.len());
    let mut total_image_refs = 0_usize;
    for raw in manifest.notes {
        if !is_safe_archive_path(&raw.body_path) {
            return Err(format!("invalid note path in archive: {}", raw.body_path));
        }
        let body_bytes = read_entry_bounded(
            &mut archive,
            &raw.body_path,
            MAX_NOTE_BYTES,
            &mut total_expanded,
        )?
        .ok_or_else(|| format!("missing note body in archive: {}", raw.body_path))?;
        let body_text = String::from_utf8(body_bytes)
            .map_err(|_| format!("note body is not valid UTF-8: {}", raw.body_path))?;

        let rendered = normalize_body(&body_text);
        let mut rendered_doc = Document::default();
        rendered_doc.push_str(&rendered);
        let content_hash = hex_sha256(rendered.as_bytes());

        let mut images = Vec::new();
        let mut seen_image_paths = HashSet::new();
        let mut seen_image_hashes = HashSet::new();
        for img in raw.images {
            if !is_safe_archive_path(&img.path) {
                return Err(format!("invalid image path in archive: {}", img.path));
            }
            total_image_refs = total_image_refs.saturating_add(1);
            if total_image_refs > MAX_IMAGES_PER_ARCHIVE {
                return Err("this Apple Notes import exceeds the image limit.".to_owned());
            }
            if !seen_image_paths.insert(img.path.clone()) {
                continue;
            }
            if !is_supported_image(&img.mime_type, &img.file_name) {
                continue;
            }
            if !read_images {
                continue;
            }
            let max_bytes = u64::try_from(MAX_IMAGE_BYTES).unwrap_or(u64::MAX);
            let Some(img_bytes) =
                read_entry_bounded(&mut archive, &img.path, max_bytes, &mut total_expanded)?
            else {
                continue;
            };
            if img_bytes.is_empty() || img_bytes.len() > MAX_IMAGE_BYTES {
                continue;
            }
            let img_hash = hex_sha256(&img_bytes);
            if !seen_image_hashes.insert(img_hash.clone()) {
                continue;
            }
            images.push(HeldImage {
                file_name: sanitize_file_name(&img.file_name, &img.mime_type),
                sha256: img_hash,
                bytes: img_bytes,
            });
        }

        notes.push(ParsedNote {
            source_id: raw.id.trim().to_owned(),
            account: raw.account.trim().to_owned(),
            folder: raw
                .folder
                .into_iter()
                .map(|part| part.trim().to_owned())
                .filter(|part| !part.is_empty())
                .collect(),
            title: raw.title.trim().to_owned(),
            created: raw.created_at.as_deref().and_then(parse_timestamp),
            modified: raw.modified_at.as_deref().and_then(parse_timestamp),
            rendered,
            rendered_doc,
            content_hash,
            degraded_plaintext: raw.degraded_plaintext,
            images,
        });
    }

    Ok(ReadExport::Export(ParsedExport {
        exported_at,
        locked_skipped: manifest.locked_skipped,
        degraded_plaintext: manifest.degraded_plaintext,
        notes,
    }))
}

/// Stable timestamp identifying when a note came into existence.
#[must_use]
pub fn identity_time(note: &ParsedNote) -> Option<Timestamp> {
    note.created.or(note.modified)
}

/// Timestamp placing the note in the owner's journal timeline.
#[must_use]
pub fn memory_time(note: &ParsedNote) -> Option<Timestamp> {
    note.modified.or(note.created)
}

fn read_entry_bounded(
    archive: &mut ZipArchive<File>,
    name: &str,
    entry_limit: u64,
    total_expanded: &mut u64,
) -> Result<Option<Vec<u8>>, String> {
    let entry = match archive.by_name(name) {
        Ok(entry) => entry,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if entry.is_dir() {
        return Ok(None);
    }
    let remaining = MAX_TOTAL_EXPANDED_BYTES.saturating_sub(*total_expanded);
    if entry.size() > entry_limit || entry.size() > remaining {
        return Err(format!("archive entry {name} exceeds size cap"));
    }
    let read_cap = entry_limit.min(remaining);
    let mut bytes = Vec::new();
    entry
        .take(read_cap.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    let actual = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    *total_expanded = total_expanded.saturating_add(actual);
    if actual > read_cap || *total_expanded > MAX_TOTAL_EXPANDED_BYTES {
        return Err(format!("archive entry {name} exceeds expanded size cap"));
    }
    Ok(Some(bytes))
}

fn is_safe_archive_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\\') || path.contains('\0') {
        return false;
    }
    path.split('/')
        .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

fn is_supported_image(mime_type: &str, file_name: &str) -> bool {
    let mime = mime_type.trim().to_ascii_lowercase();
    if IMAGE_MIMES.contains(&mime.as_str()) {
        return true;
    }
    if !mime.is_empty() {
        return false;
    }
    let ext = Path::new(file_name)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase);
    matches!(
        ext.as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "gif")
    )
}

fn sanitize_file_name(raw: &str, mime_type: &str) -> String {
    let leaf = raw.rsplit(['/', '\\']).next().unwrap_or("image").trim();
    let cleaned: String = leaf
        .chars()
        .map(|c| match c {
            '/' | '\\' | '\0' | '\r' | '\n' => '_',
            other => other,
        })
        .collect();
    if !cleaned.is_empty() && cleaned != "." && cleaned != ".." {
        return cleaned;
    }
    let ext = match mime_type.trim().to_ascii_lowercase().as_str() {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "png",
    };
    format!("image.{ext}")
}

fn parse_timestamp(raw: &str) -> Option<Timestamp> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<Timestamp>().ok()
}

fn normalize_body(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n");
    normalized.trim_end_matches('\n').to_owned()
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}
