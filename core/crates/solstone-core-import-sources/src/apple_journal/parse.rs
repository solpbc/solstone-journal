// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded, fail-closed reader for an Apple Journal export (ZIP archive or
//! unzipped `AppleJournalEntries/` folder).
//!
//! Only safe, relative HTML entries under `Entries/` and media explicitly
//! referenced by those entries under `Resources/` are read, ignoring Apple's
//! bundled UI chrome icons (`photos_icon.heic`, `quoteBubble.heic`, etc.).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use image::ImageFormat;
use jiff::Timestamp;
use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use percent_encoding::percent_decode_str;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use solstone_core_format::stored_markdown::Document;
use zip::ZipArchive;

use crate::nofollow_open::{open_descendant_regular, open_regular_file};

/// Archive upload ceiling (2 GiB, matching Evernote and Apple Notes).
pub const MAX_EXPORT_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// Maximum UTF-8 bytes per `Entries/*.html` file.
pub const MAX_ENTRY_HTML_BYTES: u64 = 4 * 1024 * 1024;

/// Maximum UTF-8 bytes for `index.html`.
pub const MAX_INDEX_HTML_BYTES: u64 = 16 * 1024 * 1024;

/// Maximum JSON bytes for a `Resources/<UUID>.json` timestamp sidecar.
pub const MAX_SIDECAR_JSON_BYTES: u64 = 64 * 1024;

/// Maximum bytes per inline image (25 MiB, matching Evernote and Apple Notes).
pub const MAX_IMAGE_BYTES: usize = 25 * 1024 * 1024;

/// Maximum bytes per embedded audio clip (256 MiB).
pub const MAX_AUDIO_BYTES: usize = 256 * 1024 * 1024;

/// Maximum number of entries admitted from one export.
pub const MAX_ENTRIES: usize = 100_000;

/// Maximum cumulative media attachments admitted across one export.
pub const MAX_MEDIA_PER_ARCHIVE: usize = 50_000;

/// Maximum cumulative expanded bytes read across all entries and media.
pub const MAX_TOTAL_EXPANDED_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Bounded probe prefix when checking whether an entry HTML belongs to Apple Journal.
const CLAIM_PROBE_BYTES: u64 = 64 * 1024;

/// Apple Core Data / Cocoa epoch (`2001-01-01T00:00:00Z`) offset from Unix epoch.
const COCOA_EPOCH_OFFSET_SECS: f64 = 978_307_200.0;

const ZIP_LOCAL_MAGIC: [u8; 4] = [b'P', b'K', 3, 4];

const CHROME_RESOURCE_NAMES: &[&str] = &[
    "photos_icon.heic",
    "quotebubble.heic",
    "audioplaybutton.heic",
    "mediaplayicon.heic",
    "podcasticon.heic",
];

const AUDIO_EXTENSIONS: &[&str] = &["m4a", "mp3", "wav", "flac", "ogg", "opus"];

/// An inline image carried alongside a journal entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeldImage {
    pub file_name: String,
    pub sha256: String,
    pub bytes: Vec<u8>,
    pub recorded_at: Option<Timestamp>,
    pub entry_index: usize,
}

/// An embedded audio recording carried alongside a journal entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeldAudio {
    pub file_name: String,
    pub sha256: String,
    pub bytes: Vec<u8>,
    pub recorded_at: Option<Timestamp>,
}

/// One parsed Apple Journal entry ready for deduplication and placement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedEntry {
    pub entry_file: String,
    pub title: String,
    pub explicit_title: Option<String>,
    pub body_markdown: String,
    pub entry_date: Option<Date>,
    pub memory_time: Option<Timestamp>,
    pub rendered: String,
    pub rendered_doc: Document,
    pub content_hash: String,
    pub asset_ids: Vec<String>,
    pub images: Vec<HeldImage>,
    pub image_slot_count: usize,
    pub audio: Vec<HeldAudio>,
    pub heic_skipped: u64,
}

/// Parsed export contents.
#[derive(Debug)]
pub struct ParsedExport {
    pub entries: Vec<ParsedEntry>,
    pub heic_skipped: u64,
}

/// Outcome of reading a candidate Apple Journal export.
#[derive(Debug)]
pub enum ReadExport {
    NotExport,
    Export(ParsedExport),
}

#[derive(Debug, Deserialize)]
struct ResourceSidecar {
    date: Option<f64>,
}

#[derive(Clone, Debug, Default)]
struct IndexMeta {
    date: Option<Date>,
    title: Option<String>,
}

enum SourceContainer {
    Zip {
        archive: ZipArchive<File>,
        prefix: String,
        names_ci: HashMap<String, String>,
    },
    Dir {
        root: PathBuf,
        resources_rel: String,
        index_rel: Option<String>,
    },
}

/// Fast check whether `path` is an Apple Journal export (ZIP archive or unzipped folder).
#[must_use]
pub fn claims_path(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return false;
    }
    if meta.is_dir() {
        return claims_directory(path);
    }
    if !meta.is_file() || meta.len() < 22 || meta.len() > MAX_EXPORT_BYTES {
        return false;
    }
    claims_zip(path)
}

fn claims_zip(path: &Path) -> bool {
    let Ok(mut file) = open_regular_file(path) else {
        return false;
    };
    let mut magic = [0_u8; 4];
    if file.read_exact(&mut magic).is_err() || magic != ZIP_LOCAL_MAGIC {
        return false;
    }
    let Ok(file) = open_regular_file(path) else {
        return false;
    };
    let Ok(archive) = ZipArchive::new(file) else {
        return false;
    };
    let Ok((mut archive, proved_names)) = crate::zip_names::prove_open_zip(archive) else {
        return false;
    };
    let Some((prefix, entry_names)) = discover_zip_layout(&proved_names) else {
        return false;
    };
    let _ = prefix;
    for name in entry_names.iter().take(4) {
        let Ok(entry) = archive.by_name(name) else {
            continue;
        };
        let mut buf = Vec::new();
        if entry.take(CLAIM_PROBE_BYTES).read_to_end(&mut buf).is_err() {
            continue;
        }
        let sample = String::from_utf8_lossy(&buf);
        if looks_like_apple_journal_html(&sample) {
            return true;
        }
    }
    false
}

fn claims_directory(path: &Path) -> bool {
    let Some((root, entries_rel)) = discover_dir_layout(path) else {
        return false;
    };
    let entries_dir = root.join(&entries_rel);
    let Ok(read_dir) = fs::read_dir(&entries_dir) else {
        return false;
    };
    let mut checked = 0_usize;
    for item in read_dir.flatten() {
        if checked >= 4 {
            break;
        }
        let Ok(ft) = item.file_type() else {
            continue;
        };
        if !ft.is_file() || ft.is_symlink() {
            continue;
        }
        let name = item.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.starts_with('.') || !is_html_filename(name_str) {
            continue;
        }
        let rel = format!("{entries_rel}/{name_str}");
        let Ok(file) = open_descendant_regular(&root, &rel) else {
            continue;
        };
        let mut buf = Vec::new();
        if file.take(CLAIM_PROBE_BYTES).read_to_end(&mut buf).is_err() {
            continue;
        }
        checked += 1;
        let sample = String::from_utf8_lossy(&buf);
        if looks_like_apple_journal_html(&sample) {
            return true;
        }
    }
    false
}

fn looks_like_apple_journal_html(html: &str) -> bool {
    let has_container =
        html.contains("class=\"pageContainer\"") || html.contains("class='pageContainer'");
    let has_section = html.contains("pageHeader")
        || html.contains("bodyText")
        || html.contains("assetGrid")
        || html.contains("reflectionPrompt");
    has_container && has_section
}

/// Read and validate an Apple Journal export (ZIP or folder), including media bytes.
pub fn read_export(path: &Path, zone: &TimeZone) -> Result<ReadExport, String> {
    read_export_with_options(path, zone, true)
}

/// Read and validate an Apple Journal export, optionally skipping image/audio byte reads
/// (used by lightweight preview sizing).
pub fn read_export_with_options(
    path: &Path,
    zone: &TimeZone,
    read_media: bool,
) -> Result<ReadExport, String> {
    let meta = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if meta.file_type().is_symlink() {
        return Ok(ReadExport::NotExport);
    }

    let (mut container, entry_files) = if meta.is_dir() {
        let Some((root, entries_rel)) = discover_dir_layout(path) else {
            return Ok(ReadExport::NotExport);
        };
        let entries = list_dir_entries(&root, &entries_rel)?;
        if entries.is_empty() {
            return Ok(ReadExport::NotExport);
        }
        let parent_prefix = entries_rel
            .strip_suffix("Entries")
            .unwrap_or_default()
            .to_owned();
        let resources_rel = format!("{parent_prefix}Resources");
        let index_candidate = format!("{parent_prefix}index.html");
        let index_rel = open_descendant_regular(&root, &index_candidate)
            .ok()
            .map(|_| index_candidate);
        (
            SourceContainer::Dir {
                root,
                resources_rel,
                index_rel,
            },
            entries,
        )
    } else if meta.is_file() {
        if meta.len() > MAX_EXPORT_BYTES {
            return Err("this Apple Journal export is over 2 GB.".to_owned());
        }
        let mut probe_file = open_regular_file(path).map_err(|error| error.to_string())?;
        let mut magic = [0_u8; 4];
        if probe_file.read_exact(&mut magic).is_err() || magic != ZIP_LOCAL_MAGIC {
            return Ok(ReadExport::NotExport);
        }
        let file = open_regular_file(path).map_err(|error| error.to_string())?;
        let archive = match ZipArchive::new(file) {
            Ok(archive) => archive,
            Err(_) => return Ok(ReadExport::NotExport),
        };
        let (archive, proved_names) = match crate::zip_names::prove_open_zip(archive) {
            Ok(proved) => proved,
            Err(_) => return Ok(ReadExport::NotExport),
        };
        let Some((prefix, entry_names)) = discover_zip_layout(&proved_names) else {
            return Ok(ReadExport::NotExport);
        };
        let mut names_ci = HashMap::with_capacity(proved_names.len());
        for raw_name in proved_names {
            if !raw_name.ends_with('/')
                && is_safe_archive_path(&raw_name)
                && !is_ignored_zip_path(&raw_name)
            {
                names_ci.insert(raw_name.to_ascii_lowercase(), raw_name);
            }
        }
        (
            SourceContainer::Zip {
                archive,
                prefix,
                names_ci,
            },
            entry_names,
        )
    } else {
        return Ok(ReadExport::NotExport);
    };

    if entry_files.len() > MAX_ENTRIES {
        return Err(
            "this Apple Journal export has more entries than your journal can take at once."
                .to_owned(),
        );
    }

    let mut total_expanded = 0_u64;
    let index_map = read_index_map(&mut container, &mut total_expanded)?;

    let mut parsed_entries = Vec::with_capacity(entry_files.len());
    let mut verified_apple_journal = false;
    let mut total_media_refs = 0_usize;
    let mut total_heic_skipped = 0_u64;
    let mut sidecar_cache: HashMap<String, Option<Timestamp>> = HashMap::new();
    let mut image_cache: HashMap<String, LoadedImage> = HashMap::new();
    let mut audio_cache: HashMap<String, Option<(String, Vec<u8>)>> = HashMap::new();

    for entry_ref in entry_files {
        let Some(html_bytes) =
            container.read_entry_bounded(&entry_ref, MAX_ENTRY_HTML_BYTES, &mut total_expanded)?
        else {
            continue;
        };
        let html = String::from_utf8_lossy(&html_bytes);
        if looks_like_apple_journal_html(&html) {
            verified_apple_journal = true;
        } else if !verified_apple_journal {
            // Keep checking remaining files before deciding NotExport; skip non-entry HTML.
            continue;
        } else {
            continue;
        }

        let file_name = entry_ref
            .rsplit('/')
            .next()
            .unwrap_or(entry_ref.as_str())
            .to_owned();
        let index_meta = index_map.get(&file_name.to_ascii_lowercase());

        let extracted = extract_entry_html(&html);

        // Resolve referenced media under Resources/ and load sidecar timestamps.
        let mut asset_ids = BTreeSet::new();
        let mut asset_timestamps: Vec<Timestamp> = Vec::new();
        let mut images = Vec::new();
        let mut audio = Vec::new();
        let mut seen_image_hashes = HashSet::new();
        let mut seen_audio_hashes = HashSet::new();
        let mut image_slot_count = 0_usize;
        let mut entry_heic_skipped = 0_u64;

        // First collect sidecar timestamps for all referenced resources so entry date/time
        // resolution works even when read_media == false (preview_size).
        for resource_name in extracted
            .image_resources
            .iter()
            .chain(extracted.audio_resources.iter())
            .chain(extracted.other_resources.iter())
        {
            if let Some(stem) = resource_stem(resource_name) {
                asset_ids.insert(stem.to_owned());
                let ts = load_sidecar_timestamp(
                    &mut container,
                    stem,
                    &mut sidecar_cache,
                    &mut total_expanded,
                )?;
                if let Some(ts) = ts {
                    asset_timestamps.push(ts);
                }
            }
        }

        // Resolve entry local date and exact timestamp (fixing Apple's UTC filename date bug).
        let header_date = extracted
            .page_header
            .as_deref()
            .and_then(parse_local_date)
            .or_else(|| index_meta.and_then(|meta| meta.date));
        let filename_date = parse_filename_date(&file_name);

        let (entry_date, memory_time) =
            resolve_entry_time(header_date, filename_date, &asset_timestamps, zone);

        // Load referenced images and audio bytes when requested.
        if read_media {
            for resource_name in &extracted.image_resources {
                if total_media_refs >= MAX_MEDIA_PER_ARCHIVE {
                    return Err(
                        "this Apple Journal export has more attachments than your journal can take at once."
                            .to_owned(),
                    );
                }
                let recorded_at = resource_stem(resource_name)
                    .and_then(|stem| sidecar_cache.get(stem).copied().flatten());
                let cache_key = resource_name.to_ascii_lowercase();
                let loaded = if let Some(cached) = image_cache.get(&cache_key) {
                    cached.clone()
                } else {
                    let fresh =
                        load_image_resource(&mut container, resource_name, &mut total_expanded)?;
                    image_cache.insert(cache_key, fresh.clone());
                    fresh
                };
                match loaded {
                    LoadedImage::Ready { file_name, bytes } => {
                        let sha256 = hex_sha256(&bytes);
                        if seen_image_hashes.insert(sha256.clone()) {
                            image_slot_count += 1;
                            total_media_refs += 1;
                            images.push(HeldImage {
                                file_name,
                                sha256,
                                bytes,
                                recorded_at,
                                entry_index: image_slot_count,
                            });
                        }
                    }
                    LoadedImage::HeicSkipped => {
                        image_slot_count += 1;
                        entry_heic_skipped += 1;
                        total_heic_skipped += 1;
                    }
                    LoadedImage::MissingOrUnsupported => {}
                }
            }

            for resource_name in &extracted.audio_resources {
                if total_media_refs >= MAX_MEDIA_PER_ARCHIVE {
                    return Err(
                        "this Apple Journal export has more attachments than your journal can take at once."
                            .to_owned(),
                    );
                }
                let recorded_at = resource_stem(resource_name)
                    .and_then(|stem| sidecar_cache.get(stem).copied().flatten());
                let cache_key = resource_name.to_ascii_lowercase();
                let loaded = if let Some(cached) = audio_cache.get(&cache_key) {
                    cached.clone()
                } else {
                    let fresh =
                        load_audio_resource(&mut container, resource_name, &mut total_expanded)?;
                    audio_cache.insert(cache_key, fresh.clone());
                    fresh
                };
                if let Some((audio_name, bytes)) = loaded {
                    let sha256 = hex_sha256(&bytes);
                    if seen_audio_hashes.insert(sha256.clone()) {
                        total_media_refs += 1;
                        audio.push(HeldAudio {
                            file_name: audio_name,
                            sha256,
                            bytes,
                            recorded_at,
                        });
                    }
                }
            }
        }

        let title = resolve_title(
            extracted.title.as_deref(),
            index_meta.and_then(|meta| meta.title.as_deref()),
            &file_name,
        );
        let explicit_title = resolve_explicit_title(
            extracted.title.as_deref(),
            index_meta.and_then(|meta| meta.title.as_deref()),
            &file_name,
        );

        let rendered = compose_entry_markdown(
            &extracted,
            &title,
            !extracted.image_resources.is_empty(),
            !extracted.audio_resources.is_empty(),
        );
        let mut rendered_doc = Document::default();
        rendered_doc.push_str(&rendered);
        let content_hash = hex_sha256(rendered.as_bytes());

        parsed_entries.push(ParsedEntry {
            entry_file: file_name,
            title,
            explicit_title,
            body_markdown: extracted.body_markdown,
            entry_date,
            memory_time,
            rendered,
            rendered_doc,
            content_hash,
            asset_ids: asset_ids.into_iter().collect(),
            images,
            image_slot_count,
            audio,
            heic_skipped: entry_heic_skipped,
        });
    }

    if !verified_apple_journal {
        return Ok(ReadExport::NotExport);
    }

    Ok(ReadExport::Export(ParsedExport {
        entries: parsed_entries,
        heic_skipped: total_heic_skipped,
    }))
}

impl SourceContainer {
    fn read_entry_bounded(
        &mut self,
        relative: &str,
        max_bytes: u64,
        total_expanded: &mut u64,
    ) -> Result<Option<Vec<u8>>, String> {
        match self {
            Self::Zip {
                archive, names_ci, ..
            } => {
                let Some(actual) = names_ci.get(&relative.to_ascii_lowercase()).cloned() else {
                    return Ok(None);
                };
                read_zip_entry_bounded(archive, &actual, max_bytes, total_expanded)
            }
            Self::Dir { root, .. } => {
                if !is_safe_archive_path(relative) {
                    return Err(format!("invalid path in Apple Journal folder: {relative}"));
                }
                let file = match open_descendant_regular(root, relative) {
                    Ok(file) => file,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                    Err(error) => return Err(format!("{relative}: {error}")),
                };
                let meta = file.metadata().map_err(|error| error.to_string())?;
                if meta.len() > max_bytes {
                    return Err(format!(
                        "file '{relative}' exceeds size limit ({max_bytes} bytes)"
                    ));
                }
                let mut bytes = Vec::new();
                let limit = max_bytes.saturating_add(1);
                file.take(limit)
                    .read_to_end(&mut bytes)
                    .map_err(|error| format!("failed reading '{relative}': {error}"))?;
                let actual = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
                *total_expanded = total_expanded
                    .checked_add(actual)
                    .ok_or_else(|| "export expanded size overflow".to_owned())?;
                if *total_expanded > MAX_TOTAL_EXPANDED_BYTES {
                    return Err("this Apple Journal export expands past the size limit.".to_owned());
                }
                if actual > max_bytes {
                    return Err(format!(
                        "file '{relative}' exceeds size limit ({max_bytes} bytes)"
                    ));
                }
                Ok(Some(bytes))
            }
        }
    }

    fn resource_path(&self, resource_name: &str) -> String {
        match self {
            Self::Zip { prefix, .. } => format!("{prefix}Resources/{resource_name}"),
            Self::Dir { resources_rel, .. } => format!("{resources_rel}/{resource_name}"),
        }
    }

    fn index_path(&self) -> Option<String> {
        match self {
            Self::Zip { prefix, .. } => Some(format!("{prefix}index.html")),
            Self::Dir { index_rel, .. } => index_rel.clone(),
        }
    }
}

fn discover_zip_layout(proved_names: &[String]) -> Option<(String, Vec<String>)> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for name in proved_names {
        if name.ends_with('/') || is_ignored_zip_path(name) || !is_safe_archive_path(name) {
            continue;
        }
        if let Some((prefix, leaf)) = split_entries_html_path(name)
            && !leaf.starts_with('.')
            && !leaf.contains('/')
        {
            groups.entry(prefix).or_default().push(name.clone());
        }
    }
    // Prefer root-level `Entries/` or a single top-level wrapper folder (e.g. `AppleJournalEntries/`).
    if groups.len() == 1 {
        let (prefix, mut files) = groups.into_iter().next()?;
        files.sort();
        return Some((prefix, files));
    }
    if let Some(mut files) = groups.remove("") {
        files.sort();
        return Some((String::new(), files));
    }
    None
}

fn split_entries_html_path(path: &str) -> Option<(String, &str)> {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        [dir, leaf] if dir.eq_ignore_ascii_case("entries") && is_html_filename(leaf) => {
            Some((String::new(), leaf))
        }
        [top, dir, leaf]
            if !top.is_empty() && dir.eq_ignore_ascii_case("entries") && is_html_filename(leaf) =>
        {
            Some((format!("{top}/"), leaf))
        }
        _ => None,
    }
}

fn discover_dir_layout(path: &Path) -> Option<(PathBuf, String)> {
    let direct = path.join("Entries");
    if is_real_dir(&direct) {
        return Some((path.to_path_buf(), "Entries".to_owned()));
    }
    let nested = path.join("AppleJournalEntries").join("Entries");
    if is_real_dir(&path.join("AppleJournalEntries")) && is_real_dir(&nested) {
        return Some((path.to_path_buf(), "AppleJournalEntries/Entries".to_owned()));
    }
    None
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir() && !meta.file_type().is_symlink())
}

fn list_dir_entries(root: &Path, entries_rel: &str) -> Result<Vec<String>, String> {
    let entries_dir = root.join(entries_rel);
    let mut found = Vec::new();
    for item in fs::read_dir(&entries_dir).map_err(|error| error.to_string())? {
        let item = item.map_err(|error| error.to_string())?;
        let ft = item.file_type().map_err(|error| error.to_string())?;
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let name = item.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.starts_with('.') || !is_html_filename(name_str) {
            continue;
        }
        found.push(format!("{entries_rel}/{name_str}"));
    }
    found.sort();
    Ok(found)
}

fn is_html_filename(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm"))
}

fn is_ignored_zip_path(path: &str) -> bool {
    path.split('/').any(|part| {
        part == "__MACOSX" || part.eq_ignore_ascii_case(".DS_Store") || part.starts_with("._")
    })
}

fn is_safe_archive_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\\') || path.contains('\0') {
        return false;
    }
    path.split('/')
        .all(|component| !component.is_empty() && component != "." && component != "..")
}

fn read_zip_entry_bounded(
    archive: &mut ZipArchive<File>,
    name: &str,
    max_bytes: u64,
    total_expanded: &mut u64,
) -> Result<Option<Vec<u8>>, String> {
    let entry = match archive.by_name(name) {
        Ok(entry) => entry,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(format!("failed reading archive entry '{name}': {error}")),
    };
    if entry.is_dir() {
        return Ok(None);
    }
    if entry.size() > max_bytes {
        return Err(format!(
            "archive entry '{name}' exceeds size limit ({max_bytes} bytes)"
        ));
    }
    let mut bytes = Vec::new();
    let limit = max_bytes.saturating_add(1);
    entry
        .take(limit)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("failed reading archive entry '{name}': {error}"))?;
    let actual = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    *total_expanded = total_expanded
        .checked_add(actual)
        .ok_or_else(|| "archive expanded size overflow".to_owned())?;
    if *total_expanded > MAX_TOTAL_EXPANDED_BYTES {
        return Err("this Apple Journal export expands past the size limit.".to_owned());
    }
    if actual > max_bytes {
        return Err(format!(
            "archive entry '{name}' exceeds size limit ({max_bytes} bytes)"
        ));
    }
    Ok(Some(bytes))
}

fn read_index_map(
    container: &mut SourceContainer,
    total_expanded: &mut u64,
) -> Result<HashMap<String, IndexMeta>, String> {
    let Some(index_path) = container.index_path() else {
        return Ok(HashMap::new());
    };
    let Some(bytes) =
        container.read_entry_bounded(&index_path, MAX_INDEX_HTML_BYTES, total_expanded)?
    else {
        return Ok(HashMap::new());
    };
    let html = String::from_utf8_lossy(&bytes);
    Ok(parse_index_html(&html))
}

fn parse_index_html(html: &str) -> HashMap<String, IndexMeta> {
    let mut map = HashMap::new();
    let mut pos = 0;
    while let Some((tag_start, tag_end, tag)) = next_tag(html, pos) {
        pos = tag_end;
        if tag.is_closing || !tag.name.eq_ignore_ascii_case("a") {
            continue;
        }
        let Some(href) = tag.attr("href") else {
            continue;
        };
        let Some(close_start) = find_closing_tag(html, tag_end, "a") else {
            continue;
        };
        let inner = &html[tag_end..close_start];
        let text = clean_inline_text(&strip_tags_to_text(inner));
        let entity_decoded = decode_html_entities(&href);
        let decoded_href = percent_decode_str(&entity_decoded).decode_utf8_lossy();
        let file_name = decoded_href
            .split('?')
            .next()
            .unwrap_or(&decoded_href)
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .trim();
        if !file_name.is_empty() && is_html_filename(file_name) {
            let (date, title) = split_index_link_label(&text);
            map.insert(file_name.to_ascii_lowercase(), IndexMeta { date, title });
        }
        let _ = tag_start;
    }
    map
}

fn split_index_link_label(text: &str) -> (Option<Date>, Option<String>) {
    // Apple's `index.html` links look like: `Dec 1, 2026 — Solstone Export Probe`
    // or `Dec 1, 2026 - Title` or just `Dec 1, 2026`.
    for sep in [" — ", " – ", " - "] {
        if let Some((left, right)) = text.split_once(sep) {
            let date = parse_local_date(left.trim());
            let title = right.trim();
            let title = (!title.is_empty()).then(|| title.to_owned());
            if date.is_some() {
                return (date, title);
            }
        }
    }
    if let Some(date) = parse_local_date(text) {
        return (Some(date), None);
    }
    (None, (!text.is_empty()).then(|| text.to_owned()))
}

#[derive(Clone)]
enum LoadedImage {
    Ready { file_name: String, bytes: Vec<u8> },
    HeicSkipped,
    MissingOrUnsupported,
}

fn load_image_resource(
    container: &mut SourceContainer,
    resource_name: &str,
    total_expanded: &mut u64,
) -> Result<LoadedImage, String> {
    let max_bytes = u64::try_from(MAX_IMAGE_BYTES).unwrap_or(u64::MAX);
    let primary_path = container.resource_path(resource_name);
    let primary_bytes = match container.read_entry_bounded(&primary_path, max_bytes, total_expanded)
    {
        Ok(bytes) => bytes,
        Err(error) if error.contains("exceeds size limit") => {
            return Ok(LoadedImage::MissingOrUnsupported);
        }
        Err(error) => return Err(error),
    };

    if let Some(bytes) = primary_bytes {
        if let Some(ext) = supported_image_magic_extension(&bytes) {
            let normalized = replace_extension(resource_name, ext);
            return Ok(LoadedImage::Ready {
                file_name: normalized,
                bytes,
            });
        }
        if looks_like_heic_bytes(&bytes) {
            // If the HTML referenced a `.heic`/`.heif` file that a repackager also emitted
            // as `.jpg`/`.jpeg`, try the converted sibling before counting HEIC skipped.
            if let Some((file_name, converted)) =
                try_converted_jpeg_sibling(container, resource_name, max_bytes, total_expanded)?
            {
                return Ok(LoadedImage::Ready {
                    file_name,
                    bytes: converted,
                });
            }
            return Ok(LoadedImage::HeicSkipped);
        }
        return Ok(LoadedImage::MissingOrUnsupported);
    }

    // Resource missing under original name (e.g. repackager replaced `.heic` with `.jpg`).
    if let Some((file_name, converted)) =
        try_converted_jpeg_sibling(container, resource_name, max_bytes, total_expanded)?
    {
        return Ok(LoadedImage::Ready {
            file_name,
            bytes: converted,
        });
    }
    Ok(LoadedImage::MissingOrUnsupported)
}

fn try_converted_jpeg_sibling(
    container: &mut SourceContainer,
    resource_name: &str,
    max_bytes: u64,
    total_expanded: &mut u64,
) -> Result<Option<(String, Vec<u8>)>, String> {
    let ext = Path::new(resource_name)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if !ext.eq_ignore_ascii_case("heic") && !ext.eq_ignore_ascii_case("heif") {
        return Ok(None);
    }
    let Some(stem) = resource_stem(resource_name) else {
        return Ok(None);
    };
    for candidate_ext in ["jpg", "jpeg"] {
        let candidate_name = format!("{stem}.{candidate_ext}");
        let candidate_path = container.resource_path(&candidate_name);
        let bytes = match container.read_entry_bounded(&candidate_path, max_bytes, total_expanded) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(error) if error.contains("exceeds size limit") => continue,
            Err(error) => return Err(error),
        };
        if let Some(actual_ext) = supported_image_magic_extension(&bytes) {
            return Ok(Some((
                replace_extension(&candidate_name, actual_ext),
                bytes,
            )));
        }
    }
    Ok(None)
}

fn load_audio_resource(
    container: &mut SourceContainer,
    resource_name: &str,
    total_expanded: &mut u64,
) -> Result<Option<(String, Vec<u8>)>, String> {
    let ext = Path::new(resource_name)
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if !AUDIO_EXTENSIONS.contains(&ext.as_str()) {
        return Ok(None);
    }
    let max_bytes = u64::try_from(MAX_AUDIO_BYTES).unwrap_or(u64::MAX);
    let path = container.resource_path(resource_name);
    let bytes = match container.read_entry_bounded(&path, max_bytes, total_expanded) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Ok(None),
        Err(error) if error.contains("exceeds size limit") => return Ok(None),
        Err(error) => return Err(error),
    };
    if bytes.is_empty() {
        return Ok(None);
    }
    Ok(Some((resource_name.to_owned(), bytes)))
}

fn load_sidecar_timestamp(
    container: &mut SourceContainer,
    stem: &str,
    cache: &mut HashMap<String, Option<Timestamp>>,
    total_expanded: &mut u64,
) -> Result<Option<Timestamp>, String> {
    if let Some(cached) = cache.get(stem) {
        return Ok(*cached);
    }
    let sidecar_name = format!("{stem}.json");
    let path = container.resource_path(&sidecar_name);
    let parsed = match container.read_entry_bounded(&path, MAX_SIDECAR_JSON_BYTES, total_expanded) {
        Ok(Some(bytes)) => serde_json::from_slice::<ResourceSidecar>(&bytes)
            .ok()
            .and_then(|sidecar| sidecar.date)
            .and_then(cocoa_seconds_to_timestamp),
        Ok(None) => None,
        Err(error) if error.contains("exceeds size limit") => None,
        Err(error) => return Err(error),
    };
    cache.insert(stem.to_owned(), parsed);
    Ok(parsed)
}

fn cocoa_seconds_to_timestamp(cocoa_secs: f64) -> Option<Timestamp> {
    if !cocoa_secs.is_finite() {
        return None;
    }
    let unix_secs = cocoa_secs + COCOA_EPOCH_OFFSET_SECS;
    if !(0.0..=4_102_444_800.0).contains(&unix_secs) {
        return None;
    }
    let whole = unix_secs.floor() as i64;
    let nanos = ((unix_secs - whole as f64) * 1_000_000_000.0).round() as i32;
    let (whole, nanos) = if nanos >= 1_000_000_000 {
        (whole + 1, nanos - 1_000_000_000)
    } else if nanos < 0 {
        (whole - 1, nanos + 1_000_000_000)
    } else {
        (whole, nanos)
    };
    Timestamp::new(whole, nanos).ok()
}

pub(crate) fn supported_image_magic_extension(bytes: &[u8]) -> Option<&'static str> {
    match image::guess_format(bytes).ok()? {
        ImageFormat::Png => Some("png"),
        ImageFormat::Jpeg => Some("jpg"),
        ImageFormat::WebP => Some("webp"),
        ImageFormat::Gif => Some("gif"),
        _ => None,
    }
}

pub(crate) fn looks_like_heic_bytes(bytes: &[u8]) -> bool {
    if bytes.len() < 12 || &bytes[4..8] != b"ftyp" {
        return false;
    }
    let brand = &bytes[8..12];
    if is_heic_brand(brand) {
        return true;
    }
    // Check compatible brands inside the ftyp box (bounded to first 64 bytes).
    let box_len = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    let end = box_len.min(bytes.len()).min(64);
    let mut offset = 16;
    while offset + 4 <= end {
        if is_heic_brand(&bytes[offset..offset + 4]) {
            return true;
        }
        offset += 4;
    }
    false
}

fn is_heic_brand(brand: &[u8]) -> bool {
    matches!(
        brand,
        b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"mif1" | b"msf1"
    )
}

fn replace_extension(file_name: &str, ext: &str) -> String {
    match file_name.rfind('.') {
        Some(dot) if dot > 0 => format!("{}.{ext}", &file_name[..dot]),
        _ => format!("{file_name}.{ext}"),
    }
}

fn resource_stem(resource_name: &str) -> Option<&str> {
    let dot = resource_name.rfind('.')?;
    (dot > 0).then_some(&resource_name[..dot])
}

fn resolve_entry_time(
    header_date: Option<Date>,
    filename_date: Option<Date>,
    asset_timestamps: &[Timestamp],
    zone: &TimeZone,
) -> (Option<Date>, Option<Timestamp>) {
    let mut sorted_assets = asset_timestamps.to_vec();
    sorted_assets.sort();

    if let Some(local_date) = header_date {
        if let Some(exact) = sorted_assets
            .iter()
            .copied()
            .find(|ts| ts.to_zoned_datetime(zone.clone()).date() == local_date)
        {
            return (Some(local_date), Some(exact));
        }
        return (Some(local_date), noon_in_zone(local_date, zone));
    }

    if let Some(fallback_date) = filename_date {
        if let Some(near_asset) = sorted_assets.iter().copied().find(|ts| {
            let asset_date = ts.to_zoned_datetime(zone.clone()).date();
            let days = fallback_date
                .until(asset_date)
                .map_or(i32::MAX, |s| s.get_days().abs());
            days <= 1
        }) {
            let local_date = near_asset.to_zoned_datetime(zone.clone()).date();
            return (Some(local_date), Some(near_asset));
        }
        return (Some(fallback_date), noon_in_zone(fallback_date, zone));
    }

    if let Some(first_asset) = sorted_assets.first().copied() {
        let local_date = first_asset.to_zoned_datetime(zone.clone()).date();
        return (Some(local_date), Some(first_asset));
    }

    (None, None)
}

fn noon_in_zone(date: Date, zone: &TimeZone) -> Option<Timestamp> {
    let dt = DateTime::new(date.year(), date.month(), date.day(), 12, 0, 0, 0).ok()?;
    zone.to_ambiguous_zoned_datetime(dt)
        .compatible()
        .ok()
        .map(|zoned| zoned.timestamp())
}

fn resolve_title(dom_title: Option<&str>, index_title: Option<&str>, entry_file: &str) -> String {
    if let Some(title) = dom_title.map(str::trim).filter(|s| !s.is_empty()) {
        return title.to_owned();
    }
    if let Some(title) = index_title.map(str::trim).filter(|s| !s.is_empty()) {
        return title.to_owned();
    }
    // Derive fallback from `YYYY-MM-DD_Some_Title.html` when present.
    let stem = entry_file
        .strip_suffix(".html")
        .or_else(|| entry_file.strip_suffix(".htm"))
        .unwrap_or(entry_file);
    let after_date = if let (Some(date_prefix), Some(sep), Some(rest)) =
        (stem.get(..10), stem.get(10..11), stem.get(11..))
        && parse_iso_date(date_prefix).is_some()
        && sep == "_"
        && !rest.is_empty()
    {
        rest
    } else if parse_iso_date(stem).is_some() {
        ""
    } else {
        stem
    };
    let cleaned = after_date
        .replace('_', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty() {
        "Journal Entry".to_owned()
    } else {
        cleaned
    }
}

/// Resolve an entry's explicit title for photo titling, returning `None` when
/// the entry is untitled (including bare date filenames, same-day collision
/// suffixes like `(1)`, or generic placeholders).
fn resolve_explicit_title(
    dom_title: Option<&str>,
    index_title: Option<&str>,
    entry_file: &str,
) -> Option<String> {
    if let Some(title) = dom_title.and_then(crate::journal_photo_title::clean_explicit_title) {
        return Some(title);
    }
    if let Some(title) = index_title.and_then(crate::journal_photo_title::clean_explicit_title) {
        return Some(title);
    }
    let stem = strip_html_extension(entry_file);
    let after_date = if let (Some(date_prefix), Some(sep), Some(rest)) =
        (stem.get(..10), stem.get(10..11), stem.get(11..))
        && parse_iso_date(date_prefix).is_some()
        && matches!(sep, "_" | " ")
        && !rest.is_empty()
    {
        rest
    } else if parse_iso_date(stem).is_some() {
        ""
    } else {
        stem
    };
    let cleaned = after_date
        .replace('_', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty()
        || is_untitled_collision_suffix(&cleaned)
        || cleaned.eq_ignore_ascii_case("Journal Entry")
        || cleaned.eq_ignore_ascii_case("Untitled")
    {
        None
    } else {
        Some(cleaned)
    }
}

fn strip_html_extension(name: &str) -> &str {
    if let Some((stem, ext)) = name.rsplit_once('.')
        && (ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm"))
    {
        stem
    } else {
        name
    }
}

fn is_untitled_collision_suffix(value: &str) -> bool {
    value
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

fn compose_entry_markdown(
    extracted: &ExtractedEntryHtml,
    title: &str,
    has_images: bool,
    has_audio: bool,
) -> String {
    let mut blocks: Vec<String> = Vec::new();
    for prompt in &extracted.reflection_prompts {
        if !prompt.is_empty() {
            blocks.push(format!("> {prompt}"));
        }
    }
    if !extracted.body_markdown.is_empty() {
        blocks.push(extracted.body_markdown.clone());
    }
    for prompt in &extracted.follow_up_prompts {
        if !prompt.is_empty() {
            blocks.push(format!("> {prompt}"));
        }
    }
    if !extracted.metadata_lines.is_empty() {
        blocks.push(extracted.metadata_lines.join("\n"));
    }
    if blocks.is_empty() {
        let mut fallback = Vec::new();
        if has_images {
            fallback.push("Photo entry");
        }
        if has_audio {
            fallback.push("Audio entry");
        }
        if fallback.is_empty() {
            blocks.push(title.to_owned());
        } else {
            blocks.push(fallback.join(" · "));
        }
    }
    blocks.join("\n\n")
}

// ---------------------------------------------------------------------------
// Tag-aware HTML extraction for Apple Journal's export template
// ---------------------------------------------------------------------------

#[derive(Default)]
struct ExtractedEntryHtml {
    page_header: Option<String>,
    title: Option<String>,
    reflection_prompts: Vec<String>,
    follow_up_prompts: Vec<String>,
    body_markdown: String,
    metadata_lines: Vec<String>,
    image_resources: Vec<String>,
    audio_resources: Vec<String>,
    other_resources: Vec<String>,
}

fn extract_entry_html(html: &str) -> ExtractedEntryHtml {
    let mut out = ExtractedEntryHtml::default();
    let mut seen_images = HashSet::new();
    let mut seen_audio = HashSet::new();
    let mut seen_other = HashSet::new();
    let mut seen_meta = HashSet::new();

    // 1. Extract top-level semantic div blocks by class.
    let mut body_chunks = Vec::new();
    let mut pos = 0;
    while let Some((tag_start, tag_end, tag)) = next_tag(html, pos) {
        pos = tag_end;
        if tag.is_closing || tag.self_closing {
            continue;
        }
        let name = tag.name.to_ascii_lowercase();
        if name == "script" || name == "style" {
            if let Some(close_end) = skip_raw_element(html, tag_end, &name) {
                pos = close_end;
            }
            continue;
        }
        if name != "div" {
            continue;
        }
        let classes = tag.classes();
        if classes.iter().any(|c| c == "pageHeader") && out.page_header.is_none() {
            if let Some((inner, next_pos)) = extract_balanced_inner(html, tag_end, "div") {
                let text = clean_inline_text(&strip_tags_to_text(inner));
                if !text.is_empty() {
                    out.page_header = Some(text);
                }
                pos = next_pos;
            }
        } else if classes.iter().any(|c| c == "title") && out.title.is_none() {
            if let Some((inner, next_pos)) = extract_balanced_inner(html, tag_end, "div") {
                let text = clean_inline_text(&strip_tags_to_text(inner));
                if !text.is_empty() {
                    out.title = Some(text);
                }
                pos = next_pos;
            }
        } else if classes.iter().any(|c| c == "reflectionPrompt") {
            if let Some((inner, next_pos)) = extract_balanced_inner(html, tag_end, "div") {
                let text = clean_inline_text(&strip_tags_to_text(inner));
                if !text.is_empty() {
                    out.reflection_prompts.push(text);
                }
                pos = next_pos;
            }
        } else if classes.iter().any(|c| c == "followUpPrompt") {
            if let Some((inner, next_pos)) = extract_balanced_inner(html, tag_end, "div") {
                let text = clean_inline_text(&strip_tags_to_text(inner));
                if !text.is_empty() {
                    out.follow_up_prompts.push(text);
                }
                pos = next_pos;
            }
        } else if classes.iter().any(|c| c == "bodyText") {
            if let Some((inner, next_pos)) = extract_balanced_inner(html, tag_end, "div") {
                // First harvest any inline anchoredAttachment media & cards inside bodyText.
                harvest_cards_and_media(
                    inner,
                    &mut out.metadata_lines,
                    &mut seen_meta,
                    &mut out.image_resources,
                    &mut seen_images,
                    &mut out.audio_resources,
                    &mut seen_audio,
                    &mut out.other_resources,
                    &mut seen_other,
                );
                let stripped = remove_divs_with_class(inner, "anchoredAttachment");
                let md = html_to_markdown(&stripped);
                if !md.is_empty() {
                    body_chunks.push(md);
                }
                pos = next_pos;
            }
        } else if classes.iter().any(|c| c == "gridItem") {
            if let Some((inner, next_pos)) = extract_balanced_inner(html, tag_end, "div") {
                let whole = &html[tag_start..next_pos];
                harvest_cards_and_media(
                    whole,
                    &mut out.metadata_lines,
                    &mut seen_meta,
                    &mut out.image_resources,
                    &mut seen_images,
                    &mut out.audio_resources,
                    &mut seen_audio,
                    &mut out.other_resources,
                    &mut seen_other,
                );
                let _ = inner;
                pos = next_pos;
            }
        } else if classes.iter().any(|c| c == "fullScreenDrawing")
            && let Some((inner, next_pos)) = extract_balanced_inner(html, tag_end, "div")
        {
            collect_media_in_fragment(
                inner,
                &mut out.image_resources,
                &mut seen_images,
                &mut out.audio_resources,
                &mut seen_audio,
                &mut out.other_resources,
                &mut seen_other,
            );
            pos = next_pos;
        }
    }

    // Also harvest any standalone `<img src="../Resources/...">` or `<audio>` in the page
    // that wasn't wrapped in a recognized `.gridItem` / `.bodyText` / `.fullScreenDrawing`.
    collect_media_in_fragment(
        html,
        &mut out.image_resources,
        &mut seen_images,
        &mut out.audio_resources,
        &mut seen_audio,
        &mut out.other_resources,
        &mut seen_other,
    );

    out.body_markdown = body_chunks.join("\n\n");
    out
}

#[allow(clippy::too_many_arguments)]
fn harvest_cards_and_media(
    fragment: &str,
    metadata_lines: &mut Vec<String>,
    seen_meta: &mut HashSet<String>,
    image_resources: &mut Vec<String>,
    seen_images: &mut HashSet<String>,
    audio_resources: &mut Vec<String>,
    seen_audio: &mut HashSet<String>,
    other_resources: &mut Vec<String>,
    seen_other: &mut HashSet<String>,
) {
    let mut pos = 0;
    while let Some((_tag_start, tag_end, tag)) = next_tag(fragment, pos) {
        pos = tag_end;
        if tag.is_closing || tag.self_closing {
            continue;
        }
        if !tag.name.eq_ignore_ascii_case("div") {
            continue;
        }
        let classes = tag.classes();
        let Some(asset_class) = classes.iter().find(|c| c.starts_with("assetType_")) else {
            continue;
        };
        let Some((inner, next_pos)) = extract_balanced_inner(fragment, tag_end, "div") else {
            continue;
        };
        if let Some(label) = extract_card_metadata(asset_class, inner)
            && seen_meta.insert(label.clone())
        {
            metadata_lines.push(label);
        }
        collect_media_in_fragment(
            inner,
            image_resources,
            seen_images,
            audio_resources,
            seen_audio,
            other_resources,
            seen_other,
        );
        pos = next_pos;
    }
    collect_media_in_fragment(
        fragment,
        image_resources,
        seen_images,
        audio_resources,
        seen_audio,
        other_resources,
        seen_other,
    );
}

fn extract_card_metadata(asset_class: &str, inner_html: &str) -> Option<String> {
    let prefix = match asset_class {
        "assetType_stateOfMind" => "Mood",
        "assetType_genericMap" | "assetType_multiPinMap" => "Place",
        "assetType_workoutIcon" | "assetType_workoutRoute" | "assetType_motionActivity" => {
            "Workout"
        }
        "assetType_thirdPartyMedia" => "Media",
        "assetType_contact" => "Contact",
        _ => return None,
    };
    let text = collect_card_text_parts(inner_html);
    if text.is_empty() {
        return None;
    }
    Some(format!("- {prefix}: {text}"))
}

fn collect_card_text_parts(html: &str) -> String {
    // Strip audio/video/script/style blocks first, then join non-empty leaf segments with " · ".
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut pos = 0;
    let bytes = html.as_bytes();
    while pos < bytes.len() {
        if bytes[pos] == b'<' {
            if let Some(after_comment) = skip_comment_or_decl(html, pos) {
                pos = after_comment;
                continue;
            }
            if let Some((start, end, tag)) = next_tag(html, pos)
                && start == pos
            {
                let trimmed = clean_inline_text(&decode_html_entities(&current));
                if !trimmed.is_empty() && !parts.iter().any(|p: &String| p == &trimmed) {
                    parts.push(trimmed);
                }
                current.clear();
                let lower = tag.name.to_ascii_lowercase();
                if !tag.is_closing
                    && !tag.self_closing
                    && matches!(lower.as_str(), "script" | "style")
                    && let Some(skip_end) = skip_raw_element(html, end, &lower)
                {
                    pos = skip_end;
                    continue;
                }
                pos = end;
                continue;
            }
            current.push('<');
            pos += 1;
        } else if let Some(ch) = html[pos..].chars().next() {
            current.push(ch);
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    let trimmed = clean_inline_text(&decode_html_entities(&current));
    if !trimmed.is_empty() && !parts.iter().any(|p| p == &trimmed) {
        parts.push(trimmed);
    }
    parts.join(" · ")
}

fn collect_media_in_fragment(
    html: &str,
    image_resources: &mut Vec<String>,
    seen_images: &mut HashSet<String>,
    audio_resources: &mut Vec<String>,
    seen_audio: &mut HashSet<String>,
    other_resources: &mut Vec<String>,
    seen_other: &mut HashSet<String>,
) {
    let mut pos = 0;
    let mut in_audio = false;
    let mut in_video = false;
    while let Some((_start, end, tag)) = next_tag(html, pos) {
        pos = end;
        let name = tag.name.to_ascii_lowercase();
        if !tag.is_closing && !tag.self_closing && matches!(name.as_str(), "script" | "style") {
            if let Some(skip_end) = skip_raw_element(html, end, &name) {
                pos = skip_end;
            }
            continue;
        }
        if name == "audio" {
            if tag.is_closing {
                in_audio = false;
            } else {
                if !tag.self_closing {
                    in_audio = true;
                }
                if let Some(src) = tag.attr("src")
                    && let Some(res) = resolve_resource_name(&src)
                    && seen_audio.insert(res.to_ascii_lowercase())
                {
                    audio_resources.push(res);
                }
            }
            continue;
        }
        if name == "video" {
            if tag.is_closing {
                in_video = false;
            } else {
                if !tag.self_closing {
                    in_video = true;
                }
                if let Some(src) = tag.attr("src")
                    && let Some(res) = resolve_resource_name(&src)
                    && seen_other.insert(res.to_ascii_lowercase())
                {
                    other_resources.push(res);
                }
            }
            continue;
        }
        if tag.is_closing {
            continue;
        }
        if name == "img" {
            if is_chrome_img_tag(&tag) {
                continue;
            }
            if let Some(src) = tag.attr("src")
                && let Some(res) = resolve_resource_name(&src)
                && !is_chrome_resource_name(&res)
                && seen_images.insert(res.to_ascii_lowercase())
            {
                image_resources.push(res);
            }
        } else if name == "source" {
            let Some(src) = tag.attr("src") else {
                continue;
            };
            let Some(res) = resolve_resource_name(&src) else {
                continue;
            };
            if is_chrome_resource_name(&res) {
                continue;
            }
            let mime = tag.attr("type").unwrap_or_default().to_ascii_lowercase();
            let is_audio_ext = Path::new(&res)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()));
            if in_audio || (!in_video && (mime.starts_with("audio/") || is_audio_ext)) {
                if seen_audio.insert(res.to_ascii_lowercase()) {
                    audio_resources.push(res);
                }
            } else if seen_other.insert(res.to_ascii_lowercase()) {
                other_resources.push(res);
            }
        }
    }
}

fn is_chrome_img_tag(tag: &HtmlTag) -> bool {
    tag.classes().iter().any(|c| {
        c.eq_ignore_ascii_case("mediaPlayIcon")
            || c.eq_ignore_ascii_case("audioPlayButton")
            || c.eq_ignore_ascii_case("photoBannerIcon")
    })
}

fn is_chrome_resource_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    CHROME_RESOURCE_NAMES.contains(&lower.as_str())
}

fn resolve_resource_name(raw_src: &str) -> Option<String> {
    let decoded = decode_html_entities(raw_src);
    let trimmed = decoded.trim();
    if trimmed.is_empty()
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("data:")
    {
        return None;
    }
    let without_query = trimmed.split('?').next().unwrap_or(trimmed);
    let without_frag = without_query.split('#').next().unwrap_or(without_query);
    let percent_decoded = percent_decode_str(without_frag).decode_utf8_lossy();
    let normalized = percent_decoded.replace('\\', "/");
    let rel = normalized
        .strip_prefix("../Resources/")
        .or_else(|| normalized.strip_prefix("./Resources/"))
        .or_else(|| normalized.strip_prefix("Resources/"))
        .or_else(|| normalized.strip_prefix("../resources/"))
        .or_else(|| normalized.strip_prefix("resources/"))?;
    if rel.is_empty() || rel.contains('/') || rel == "." || rel == ".." || rel.contains('\0') {
        return None;
    }
    Some(rel.to_owned())
}

fn remove_divs_with_class(html: &str, target_class: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut pos = 0;
    while pos < html.len() {
        let Some((tag_start, tag_end, tag)) = next_tag(html, pos) else {
            out.push_str(&html[pos..]);
            break;
        };
        if !tag.is_closing
            && !tag.self_closing
            && tag.name.eq_ignore_ascii_case("div")
            && tag.classes().iter().any(|c| c == target_class)
            && let Some((_inner, next_pos)) = extract_balanced_inner(html, tag_end, "div")
        {
            out.push_str(&html[pos..tag_start]);
            pos = next_pos;
            continue;
        }
        out.push_str(&html[pos..tag_end]);
        pos = tag_end;
    }
    out
}

fn html_to_markdown(html: &str) -> String {
    let mut out = String::new();
    let mut pos = 0;
    let mut link_href: Option<String> = None;
    let mut link_text = String::new();
    let mut list_stack: Vec<Option<usize>> = Vec::new();
    let mut in_blockquote = false;

    while pos < html.len() {
        if html.as_bytes()[pos] == b'<' {
            if let Some(after_comment) = skip_comment_or_decl(html, pos) {
                pos = after_comment;
                continue;
            }
            let Some((start, end, tag)) = next_tag(html, pos) else {
                if link_href.is_some() {
                    link_text.push('<');
                } else {
                    if in_blockquote && out.ends_with('\n') {
                        out.push_str("> ");
                    }
                    out.push('<');
                }
                pos += 1;
                continue;
            };
            if start != pos {
                if link_href.is_some() {
                    link_text.push('<');
                } else {
                    if in_blockquote && out.ends_with('\n') {
                        out.push_str("> ");
                    }
                    out.push('<');
                }
                pos += 1;
                continue;
            }
            pos = end;
            let name = tag.name.to_ascii_lowercase();
            if !tag.is_closing && !tag.self_closing && matches!(name.as_str(), "script" | "style") {
                pos = skip_raw_element(html, end, &name).unwrap_or(html.len());
                continue;
            }
            match name.as_str() {
                "br" => {
                    if link_href.is_some() {
                        link_text.push('\n');
                    } else {
                        out.push('\n');
                    }
                }
                "p" | "div" => {
                    if tag.is_closing {
                        ensure_paragraph_break(&mut out);
                    }
                }
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    if !tag.is_closing {
                        ensure_paragraph_break(&mut out);
                        let level = name[1..].parse::<usize>().unwrap_or(2).min(6);
                        for _ in 0..level {
                            out.push('#');
                        }
                        out.push(' ');
                    } else {
                        ensure_paragraph_break(&mut out);
                    }
                }
                "ul" => {
                    if !tag.is_closing {
                        ensure_line_break(&mut out);
                        list_stack.push(None);
                    } else {
                        list_stack.pop();
                        ensure_paragraph_break(&mut out);
                    }
                }
                "ol" => {
                    if !tag.is_closing {
                        ensure_line_break(&mut out);
                        list_stack.push(Some(1));
                    } else {
                        list_stack.pop();
                        ensure_paragraph_break(&mut out);
                    }
                }
                "li" => {
                    if !tag.is_closing {
                        ensure_line_break(&mut out);
                        let indent = "  ".repeat(list_stack.len().saturating_sub(1));
                        out.push_str(&indent);
                        match list_stack.last_mut() {
                            Some(Some(num)) => {
                                out.push_str(&format!("{num}. "));
                                *num += 1;
                            }
                            _ => out.push_str("- "),
                        }
                    } else {
                        ensure_line_break(&mut out);
                    }
                }
                "blockquote" => {
                    if !tag.is_closing {
                        ensure_paragraph_break(&mut out);
                        in_blockquote = true;
                        out.push_str("> ");
                    } else {
                        in_blockquote = false;
                        ensure_paragraph_break(&mut out);
                    }
                }
                "strong" | "b" => {
                    if link_href.is_none() {
                        out.push_str("**");
                    }
                }
                "em" | "i" => {
                    if link_href.is_none() {
                        out.push('*');
                    }
                }
                "a" => {
                    if !tag.is_closing {
                        let href = tag
                            .attr("href")
                            .map(|h| decode_html_entities(&h).trim().to_owned())
                            .filter(|h| is_safe_markdown_href(h));
                        if href.is_some() {
                            link_href = href;
                            link_text.clear();
                        }
                    } else if let Some(href) = link_href.take() {
                        let text = clean_inline_text(&link_text);
                        if text.is_empty() || text == href {
                            out.push_str(&href);
                        } else {
                            out.push_str(&format!("[{text}]({href})"));
                        }
                        link_text.clear();
                    }
                }
                _ => {}
            }
        } else {
            let next_lt = html[pos..].find('<').map_or(html.len(), |i| pos + i);
            let raw_text = &html[pos..next_lt];
            let decoded = decode_html_entities(raw_text).replace(['\u{200B}', '\u{FEFF}'], "");
            pos = next_lt;
            if link_href.is_some() {
                link_text.push_str(&decoded);
            } else {
                let normalized = normalize_inline_whitespace(&decoded);
                if !normalized.is_empty() {
                    if in_blockquote && out.ends_with('\n') {
                        out.push_str("> ");
                    }
                    out.push_str(&normalized);
                }
            }
        }
    }

    if let Some(href) = link_href.take() {
        let text = clean_inline_text(&link_text);
        if text.is_empty() || text == href {
            out.push_str(&href);
        } else {
            out.push_str(&format!("[{text}]({href})"));
        }
    }

    normalize_markdown_blocks(&out)
}

fn ensure_line_break(out: &mut String) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
}

fn ensure_paragraph_break(out: &mut String) {
    if out.is_empty() {
        return;
    }
    if out.ends_with("\n\n") {
        return;
    }
    if out.ends_with('\n') {
        out.push('\n');
    } else {
        out.push_str("\n\n");
    }
}

fn normalize_inline_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_space = false;
    for ch in text.chars() {
        let is_ws = ch == '\n' || ch == '\r' || ch == '\t' || ch == ' ' || ch == '\u{00A0}';
        if is_ws {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out
}

fn normalize_markdown_blocks(raw: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut blank_run = 0_usize;
    for line in raw.replace("\r\n", "\n").lines() {
        let cleaned = line.replace(['\u{200B}', '\u{FEFF}'], "").trim().to_owned();
        // Drop empty emphasis markers or bare blockquote prefixes left by empty `<p>` tags.
        if cleaned.is_empty()
            || cleaned == "**"
            || cleaned == "****"
            || cleaned == "*"
            || cleaned == ">"
        {
            if !lines.is_empty() && blank_run == 0 {
                lines.push(String::new());
                blank_run += 1;
            }
            continue;
        }
        blank_run = 0;
        lines.push(cleaned);
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines.join("\n")
}

fn clean_inline_text(text: &str) -> String {
    text.replace(['\u{200B}', '\u{FEFF}', '\u{00A0}'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_tags_to_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut pos = 0;
    while pos < html.len() {
        if html.as_bytes()[pos] == b'<' {
            if let Some(after_comment) = skip_comment_or_decl(html, pos) {
                pos = after_comment;
                continue;
            }
            if let Some((start, end, tag)) = next_tag(html, pos)
                && start == pos
            {
                let lower = tag.name.to_ascii_lowercase();
                if !tag.is_closing
                    && !tag.self_closing
                    && matches!(lower.as_str(), "script" | "style")
                {
                    pos = skip_raw_element(html, end, &lower).unwrap_or(html.len());
                    continue;
                }
                if matches!(lower.as_str(), "br" | "p" | "div" | "li") {
                    out.push(' ');
                }
                pos = end;
                continue;
            }
            out.push('<');
            pos += 1;
        } else {
            let next_lt = html[pos..].find('<').map_or(html.len(), |i| pos + i);
            out.push_str(&decode_html_entities(&html[pos..next_lt]));
            pos = next_lt;
        }
    }
    out
}

struct HtmlTag {
    name: String,
    attrs: Vec<(String, String)>,
    is_closing: bool,
    self_closing: bool,
}

impl HtmlTag {
    fn attr(&self, wanted: &str) -> Option<String> {
        self.attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(wanted))
            .map(|(_, v)| v.clone())
    }

    fn classes(&self) -> Vec<String> {
        self.attr("class")
            .map(|raw| {
                raw.split_whitespace()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    }
}

fn skip_comment_or_decl(html: &str, pos: usize) -> Option<usize> {
    let rest = html.get(pos + 1..)?;
    if rest.starts_with("!--") {
        return Some(rest.find("-->").map_or(html.len(), |end| pos + 1 + end + 3));
    }
    if rest.starts_with('!') || rest.starts_with('?') {
        return Some(rest.find('>').map_or(html.len(), |gt| pos + 1 + gt + 1));
    }
    None
}

fn next_tag(html: &str, from: usize) -> Option<(usize, usize, HtmlTag)> {
    let bytes = html.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        let rel = html[i..].find('<')?;
        let start = i + rel;
        if let Some(after) = skip_comment_or_decl(html, start) {
            i = after;
            continue;
        }
        // Per HTML5 tokenization, a tag must begin with `<[A-Za-z]` or `</[A-Za-z]`.
        let is_tag_start = match bytes.get(start + 1).copied() {
            Some(b) if b.is_ascii_alphabetic() => true,
            Some(b'/') => bytes.get(start + 2).is_some_and(u8::is_ascii_alphabetic),
            _ => false,
        };
        if !is_tag_start {
            i = start + 1;
            continue;
        }
        // Scan until unquoted `>`.
        let mut cursor = start + 1;
        let mut quote: Option<u8> = None;
        let mut end = None;
        while cursor < bytes.len() {
            let b = bytes[cursor];
            match quote {
                Some(q) if b == q => quote = None,
                Some(_) => {}
                None if b == b'"' || b == b'\'' => quote = Some(b),
                None if b == b'>' => {
                    end = Some(cursor + 1);
                    break;
                }
                None => {}
            }
            cursor += 1;
        }
        let end = end?;
        let inner = html[start + 1..end - 1].trim_end();
        if let Some(tag) = parse_tag_inner(inner) {
            return Some((start, end, tag));
        }
        i = start + 1;
    }
    None
}

fn parse_tag_inner(inner: &str) -> Option<HtmlTag> {
    let (is_closing, rest) = if let Some(stripped) = inner.strip_prefix('/') {
        (true, stripped.trim_start())
    } else {
        (false, inner)
    };
    let (self_closing, rest) = if !is_closing {
        if let Some(stripped) = rest.strip_suffix('/') {
            (true, stripped.trim_end())
        } else {
            (false, rest)
        }
    } else {
        (false, rest)
    };
    let name_end = rest
        .find(|c: char| c.is_ascii_whitespace() || c == '/')
        .unwrap_or(rest.len());
    let name = &rest[..name_end];
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b':')
    {
        return None;
    }
    let attrs = if is_closing {
        Vec::new()
    } else {
        parse_tag_attrs(&rest[name_end..])
    };
    Some(HtmlTag {
        name: name.to_owned(),
        attrs,
        is_closing,
        self_closing,
    })
}

fn parse_tag_attrs(raw: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let key_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        if i == key_start {
            i += 1;
            continue;
        }
        let key = raw[key_start..i].to_owned();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= bytes.len() {
                attrs.push((key, String::new()));
                break;
            }
            if bytes[i] == b'"' || bytes[i] == b'\'' {
                let q = bytes[i];
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != q {
                    i += 1;
                }
                let val = raw[val_start..i].to_owned();
                if i < bytes.len() {
                    i += 1;
                }
                attrs.push((key, val));
            } else {
                let val_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                attrs.push((key, raw[val_start..i].to_owned()));
            }
        } else {
            attrs.push((key, String::new()));
        }
    }
    attrs
}

fn extract_balanced_inner<'a>(
    html: &'a str,
    content_start: usize,
    tag_name: &str,
) -> Option<(&'a str, usize)> {
    let mut depth = 1_usize;
    let mut pos = content_start;
    while let Some((start, end, tag)) = next_tag(html, pos) {
        pos = end;
        if !tag.is_closing
            && !tag.self_closing
            && (tag.name.eq_ignore_ascii_case("script") || tag.name.eq_ignore_ascii_case("style"))
        {
            let lower = tag.name.to_ascii_lowercase();
            pos = skip_raw_element(html, end, &lower)?;
            continue;
        }
        if tag.name.eq_ignore_ascii_case(tag_name) {
            if tag.is_closing {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some((&html[content_start..start], end));
                }
            } else if !tag.self_closing {
                depth += 1;
            }
        }
    }
    None
}

fn find_closing_tag(html: &str, from: usize, tag_name: &str) -> Option<usize> {
    let mut pos = from;
    while let Some((start, end, tag)) = next_tag(html, pos) {
        pos = end;
        if tag.is_closing && tag.name.eq_ignore_ascii_case(tag_name) {
            return Some(start);
        }
    }
    None
}

fn skip_raw_element(html: &str, from: usize, tag_name: &str) -> Option<usize> {
    let bytes = html.as_bytes();
    let needle = tag_name.as_bytes();
    let mut pos = from;
    while pos + 2 + needle.len() < bytes.len() {
        if bytes[pos] == b'<' && bytes[pos + 1] == b'/' {
            let name_start = pos + 2;
            let name_end = name_start + needle.len();
            if bytes[name_start..name_end].eq_ignore_ascii_case(needle) {
                let after = bytes[name_end];
                if after == b'>' || after == b'/' || after.is_ascii_whitespace() {
                    if let Some(gt) = html[name_end..].find('>') {
                        return Some(name_end + gt + 1);
                    }
                    return Some(html.len());
                }
            }
        }
        pos += 1;
    }
    None
}

fn is_safe_markdown_href(href: &str) -> bool {
    let lower = href.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
}

fn decode_html_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        let search_len = rest.len().min(13);
        let semi = rest.as_bytes()[..search_len]
            .iter()
            .position(|&b| b == b';');
        let Some(semi) = semi else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..semi];
        if let Some(decoded) = decode_single_entity(entity) {
            out.push_str(&decoded);
            rest = &rest[semi + 1..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

fn decode_single_entity(entity: &str) -> Option<String> {
    if let Some(hex) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
    {
        let code = u32::from_str_radix(hex, 16).ok()?;
        return char::from_u32(code).map(|c| c.to_string());
    }
    if let Some(dec) = entity.strip_prefix('#') {
        let code = dec.parse::<u32>().ok()?;
        return char::from_u32(code).map(|c| c.to_string());
    }
    let mapped = match entity {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => " ",
        "mdash" => "—",
        "ndash" => "–",
        "hellip" => "…",
        "lsquo" => "\u{2018}",
        "rsquo" => "\u{2019}",
        "ldquo" => "\u{201C}",
        "rdquo" => "\u{201D}",
        "middot" => "·",
        _ => return None,
    };
    Some(mapped.to_owned())
}

// ---------------------------------------------------------------------------
// Date parsing (English, ISO, day-first, CJK, and filename fallback)
// ---------------------------------------------------------------------------

pub(crate) fn parse_local_date(raw: &str) -> Option<Date> {
    let cleaned = clean_inline_text(raw);
    if cleaned.is_empty() {
        return None;
    }
    if let Some(iso) = parse_iso_date(&cleaned) {
        return Some(iso);
    }
    if let Some(cjk) = parse_cjk_date(&cleaned) {
        return Some(cjk);
    }
    // Strip optional leading weekday (`Tuesday, December 1, 2026` -> `December 1, 2026`).
    let without_weekday = match cleaned.split_once(',') {
        Some((left, right))
            if parse_month_name(left.trim()).is_none()
                && !left.chars().any(|c| c.is_ascii_digit()) =>
        {
            right.trim()
        }
        _ => cleaned.as_str(),
    };
    let tokens: Vec<String> = without_weekday
        .split(|c: char| c.is_ascii_whitespace() || c == ',' || c == '.')
        .filter(|t| !t.is_empty())
        .filter(|t| {
            let lower = t.to_lowercase();
            !matches!(lower.as_str(), "de" | "del")
        })
        .map(str::to_owned)
        .collect();

    let try_triplet = |a: &str, b: &str, c: &str| -> Option<Date> {
        let year: i16 = c.parse().ok()?;
        if !(1970..=2100).contains(&year) {
            return None;
        }
        // Month Day Year (e.g. `December 1 2026`, `Dec 1st 2026`)
        if let (Some(month), Some(day)) = (parse_month_name(a), parse_day_number(b)) {
            return Date::new(year, month, day).ok();
        }
        // Day Month Year (e.g. `1 December 2026`, `1er décembre 2026`)
        if let (Some(day), Some(month)) = (parse_day_number(a), parse_month_name(b)) {
            return Date::new(year, month, day).ok();
        }
        None
    };

    if tokens.len() == 3 {
        return try_triplet(&tokens[0], &tokens[1], &tokens[2]);
    }
    // `Weekday DD Month YYYY` or `Weekday Month DD YYYY` without comma.
    if tokens.len() == 4 {
        return try_triplet(&tokens[1], &tokens[2], &tokens[3]);
    }
    None
}

fn parse_day_number(token: &str) -> Option<i8> {
    let lower = token.to_ascii_lowercase();
    let digits = lower
        .strip_suffix("er")
        .or_else(|| lower.strip_suffix("st"))
        .or_else(|| lower.strip_suffix("nd"))
        .or_else(|| lower.strip_suffix("rd"))
        .or_else(|| lower.strip_suffix("th"))
        .unwrap_or(&lower);
    digits.parse::<i8>().ok()
}

fn parse_filename_date(file_name: &str) -> Option<Date> {
    let prefix = file_name.get(..10)?;
    parse_iso_date(prefix)
}

fn parse_iso_date(raw: &str) -> Option<Date> {
    let normalized = raw.replace(['/', '.'], "-");
    let parts: Vec<&str> = normalized.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 {
        return None;
    }
    let year: i16 = parts[0].parse().ok()?;
    let month: i8 = parts[1].parse().ok()?;
    let day: i8 = parts[2].parse().ok()?;
    if !(1970..=2100).contains(&year) {
        return None;
    }
    Date::new(year, month, day).ok()
}

fn parse_cjk_date(raw: &str) -> Option<Date> {
    for (y_sep, m_sep, d_sep) in [('年', '月', '日'), ('년', '월', '일')] {
        if let Some((year_str, rest)) = raw.split_once(y_sep)
            && let Some((month_str, rest)) = rest.split_once(m_sep)
            && let Some((day_str, _)) = rest.split_once(d_sep)
        {
            let year: i16 = year_str
                .trim()
                .rsplit(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()?;
            let month: i8 = month_str.trim().parse().ok()?;
            let day: i8 = day_str.trim().parse().ok()?;
            if (1970..=2100).contains(&year) {
                return Date::new(year, month, day).ok();
            }
        }
    }
    None
}

fn parse_month_name(token: &str) -> Option<i8> {
    let lower = token.trim_end_matches('.').to_lowercase();
    Some(match lower.as_str() {
        "jan" | "january" | "janv" | "janvier" | "januar" | "ene" | "enero" | "gen" | "gennaio" => {
            1
        }
        "feb" | "february" | "févr" | "fevr" | "fév" | "fev" | "février" | "fevrier"
        | "februar" | "febrero" | "febbraio" => 2,
        "mar" | "march" | "mars" | "mär" | "märz" | "marz" | "marzo" => 3,
        "apr" | "april" | "avr" | "avril" | "abr" | "abril" | "aprile" => 4,
        "may" | "mai" | "mayo" | "mag" | "maggio" => 5,
        "jun" | "june" | "juin" | "juni" | "junio" | "giu" | "giugno" => 6,
        "jul" | "july" | "juil" | "juillet" | "juli" | "julio" | "lug" | "luglio" => 7,
        "aug" | "august" | "août" | "aout" | "ago" | "agosto" => 8,
        "sep" | "sept" | "september" | "septembre" | "septiembre" | "set" | "settembre" => 9,
        "oct" | "october" | "octobre" | "okt" | "oktober" | "octubre" | "ott" | "ottobre" => 10,
        "nov" | "november" | "novembre" | "noviembre" => 11,
        "dec" | "december" | "déc" | "décembre" | "decembre" | "dez" | "dezember" | "dic"
        | "diciembre" | "dicembre" => 12,
        _ => return None,
    })
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}
