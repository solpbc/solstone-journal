// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Independently readable imported items that share their enclosing segment's facets.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::kinds::Kind;
use crate::attachment::{FileType, file_type};

pub const ITEMS_DIR: &str = "items";
pub const INPUT_FILE: &str = "input.json";
pub const STATE_FILE: &str = "state.json";
pub const REF_FILE: &str = "ref.json";
pub const INDEX_FILE: &str = "index.json";
pub const RAW_PREFIX: &str = "att_";
/// Whose pictures a segment of posts holds, and which post each belongs to.
pub const PICTURES_FILE: &str = "pictures.json";

/// Maximum bounded exponential-backoff sleeps for non-blocking per-image vision
/// refusals (`1m, 2m, 4m, 8m, 16m, 32m` = 63m span); attempt 7 settles `"failed"`.
pub const MAX_VISION_REFUSAL_RETRIES: u32 = 6;
/// Calm poll interval (64 minutes) for host/config holds and capped transient waits.
pub const CALM_RETRY_DELAY_SECS: i64 = 60 << 6;
/// Number of short exponential steps during which a transient outage keeps thinking waiting.
pub const TRANSIENT_THINKING_BLOCK_STEPS: u32 = 3;

const MAX_SIDECAR_BYTES: usize = 64 * 1024;
const MAX_INDEX_BYTES: usize = 1024 * 1024;

/// Transient landing metadata written before `att_<id>.<ext>` is renamed into place
/// and removed last after settlement (and after raw unlink when `!keep_original`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentInput {
    pub name: String,
    pub mime: String,
    pub keep_original: bool,
}

/// One picture on a post, as `pictures.json` lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentPicture {
    pub attachment_id: String,
    pub name: String,
    pub mime: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sender: String,
    /// The entry in the segment's text it belongs to, from zero.
    pub post: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PicturesFile {
    pub pictures: Vec<SegmentPicture>,
}

/// Single per-item state and backoff record stored at `items/<id>/state.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentStateRecord {
    pub state: String,
    #[serde(default)]
    pub settled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partial: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_original: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backoff_step: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vision_refusals: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking_off: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_worker_missing: Option<bool>,
}

/// Pointer stored at `items/<id>/ref.json` when a shared parent attachment is hosted
/// in another email segment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentRef {
    pub day: String,
    pub segment: String,
}

/// One raw `att_<64hex>.<ext>` file awaiting Sense reading or post-settlement cleanup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingRawAttachment {
    pub id: String,
    pub file_name: String,
    pub path: PathBuf,
    pub wait: Option<String>,
    pub retry_after: Option<i64>,
    pub thinking_off: bool,
    pub pdf_worker_missing: bool,
}

/// Exhaustive partition of regular `att_<64hex>.<ext>` files inside an `import.email` segment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PendingRawAttachments {
    /// Unsettled files that still withhold segment thinking.
    pub unread: Vec<PendingRawAttachment>,
    /// Unsettled files held in calm backoff that do not block segment thinking.
    pub waiting: Vec<PendingRawAttachment>,
    /// Settled files with `keep_original == false` whose raw file still awaits unlink.
    pub needs_cleanup: Vec<PendingRawAttachment>,
}

/// Occurrence identity, independent of a filename, payload digest or filesystem path.
pub fn valid_id(id: &str) -> bool {
    id.len() == 64
        && id
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// Bluesky assigns one stream to each stable AT record.
pub fn social_stream(stream: &str) -> bool {
    stream.strip_prefix("import.bluesky.").is_some_and(valid_id)
}

/// Messenger chats from a Facebook export. Each chat has its own stream.
pub const MESSENGER_PREFIX: &str = "import.facebook_messenger.";

/// Chats from a LinkedIn export, one stream for each.
pub const LINKEDIN_CHAT_PREFIX: &str = "import.linkedin_messages.";

pub const INSTAGRAM_CHAT_PREFIX: &str = "import.instagram_messages.";

pub fn instagram_chat_stream(stream: &str) -> bool {
    numbered(stream, INSTAGRAM_CHAT_PREFIX)
}

pub fn picture_chat_stream(stream: &str) -> bool {
    messenger_stream(stream)
        || instagram_chat_stream(stream)
        || telegram_stream(stream)
        || whatsapp_stream(stream)
}

pub const TIKTOK_CHAT_PREFIX: &str = "import.tiktok_messages.";
pub const TELEGRAM_PREFIX: &str = "import.telegram.";

pub fn telegram_stream(stream: &str) -> bool {
    numbered(stream, TELEGRAM_PREFIX)
}

fn numbered(stream: &str, prefix: &str) -> bool {
    stream.strip_prefix(prefix).is_some_and(|id| {
        id.len() == 12
            && id
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    })
}

pub fn messenger_stream(stream: &str) -> bool {
    numbered(stream, MESSENGER_PREFIX)
}

pub const WHATSAPP_PREFIX: &str = "import.whatsapp.";

pub fn whatsapp_stream(stream: &str) -> bool {
    numbered(stream, WHATSAPP_PREFIX)
}

pub fn linkedin_chat_stream(stream: &str) -> bool {
    numbered(stream, LINKEDIN_CHAT_PREFIX)
}

/// Whether a stream is one imported chat between people, whichever service it
/// came from.
pub fn chat_stream(stream: &str) -> bool {
    picture_chat_stream(stream)
        || linkedin_chat_stream(stream)
        || numbered(stream, TIKTOK_CHAT_PREFIX)
}

/// Whether everything on a stream is social media, whichever service it came
/// from. Permissions, topics and prompts ask this; [`social_stream`] only names
/// Bluesky's records.
///
/// ⚠ A source added here can be read by every agent the owner already allowed
/// social media. Keep that permission's description true of it.
pub fn social_source(stream: &str) -> bool {
    matches!(
        stream,
        "import.facebook" | "import.instagram" | "import.linkedin" | "import.tiktok"
    ) || social_stream(stream)
}

/// Whether everything on a stream is what Home Assistant reported.
pub fn home_source(stream: &str) -> bool {
    stream.starts_with("import.home-assistant.")
}

/// The people an import says the owner connected with, as text and as rows.
pub const CONNECTIONS_PASSAGE: &str = "connections_transcript.md";
pub const CONNECTIONS_ROWS: &str = "connections.jsonl";

/// Whether a file is such a list. It is found by search and never thought about.
pub fn is_connections_list(path: &str) -> bool {
    matches!(
        path.rsplit('/').next(),
        Some(CONNECTIONS_PASSAGE | CONNECTIONS_ROWS)
    )
}

/// Whether a stream's segments can hold attachments that are read on their own.
/// This is the question for how those files are kept and which general addresses
/// refuse them. Bluesky's pictures aren't opened as items either: the item
/// opener and a search result's link ask [`thinking_waits_for_attachments`].
pub fn attachment_stream(stream: &str) -> bool {
    thinking_waits_for_attachments(stream) || social_stream(stream)
}

/// [`attachment_stream`], for a stream name that came in a path or an address,
/// where a filesystem may not tell capitals apart.
pub fn holds_private_items(stream: &str) -> bool {
    attachment_stream(&stream.to_ascii_lowercase())
}

/// Whether a segment is thought about only once its attachments have been read.
/// Bluesky's posts are not held for theirs, so this says nothing about whether
/// a stream has any.
pub fn thinking_waits_for_attachments(stream: &str) -> bool {
    matches!(
        stream,
        "import.email" | "import.facebook" | "import.instagram"
    ) || picture_chat_stream(stream)
}

/// The file that shows a segment of this stream is complete.
fn parent_record(stream: Option<&str>) -> &'static str {
    match stream {
        Some("import.facebook" | "import.instagram") => "social_transcript.md",
        Some(stream) if social_stream(stream) => "social.json",
        _ => "conversation_transcript.jsonl",
    }
}

/// A segment of posts divided into its entries, each with when it was made.
/// Entries are divided by a rule. Words holding a rule of their own would move
/// every later entry, so nothing comes back unless the count agrees with the
/// segment's records.
pub fn split_posts<'a>(text: &'a str, snapshot: &[u8]) -> Option<Vec<(&'a str, Option<i64>)>> {
    let snapshot: Value = serde_json::from_slice(snapshot).ok()?;
    let records = snapshot["records"].as_array()?;
    let posts: Vec<_> = text.trim().split("\n\n---\n\n").collect();
    (posts.len() == records.len()).then(|| {
        posts
            .into_iter()
            .zip(records.iter().map(|record| record["at"].as_i64()))
            .collect()
    })
}

/// Whether a segment holds pictures added to albums, which no post names.
pub fn holds_album_pictures(segment: &Path) -> bool {
    read_regular_bounded(&segment.join("social.json"), MAX_INDEX_BYTES)
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .is_some_and(|snapshot| snapshot["records"][0]["surface"] == "album")
}

/// The pictures a segment of posts lists, in the order its text has them.
pub fn read_pictures(segment: &Path) -> Vec<SegmentPicture> {
    read_regular_bounded(&segment.join(PICTURES_FILE), MAX_INDEX_BYTES)
        .and_then(|bytes| serde_json::from_slice::<PicturesFile>(&bytes).ok())
        .map(|file| file.pictures)
        .unwrap_or_default()
}

pub fn social_path(relative: &str) -> bool {
    let mut parts = relative
        .strip_prefix("chronicle/")
        .unwrap_or(relative)
        .split('/');
    parts.next().is_some_and(crate::segment::is_date_key) && parts.next().is_some_and(social_source)
}

/// Parse a reserved raw attachment filename (`att_<64-lowercase-hex>.<1..=10-lowercase-alnum>`).
pub fn parse_raw_attachment_name(name: &str) -> Option<(&str, &str)> {
    let rest = name.strip_prefix(RAW_PREFIX)?;
    let (id, ext) = rest.split_once('.')?;
    let valid_ext = !ext.is_empty()
        && ext.len() <= 10
        && ext
            .bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase());
    (valid_id(id) && valid_ext).then_some((id, ext))
}

/// Case-insensitive check for raw attachment filenames (for path-blocking on
/// case-insensitive filesystems such as Windows and macOS).
pub fn is_raw_attachment_name_ci(name: &str) -> bool {
    name.is_ascii()
        && name.len() >= RAW_PREFIX.len() + 64 + 2
        && name.len() <= RAW_PREFIX.len() + 64 + 1 + 10
        && parse_raw_attachment_name(&name.to_ascii_lowercase()).is_some()
}

/// Canonical safe lowercase extension (1..=10 ASCII alphanumerics) for landing a raw attachment.
pub fn raw_attachment_ext(name: &str, mime: &str) -> String {
    let base_mime = mime
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let canonical_for_mime = match base_mime.as_str() {
        "application/pdf" => Some("pdf"),
        "image/jpeg" | "image/jpg" => Some("jpg"),
        "image/png" => Some("png"),
        "image/webp" => Some("webp"),
        "image/gif" => Some("gif"),
        "text/markdown" | "text/x-markdown" => Some("md"),
        "text/plain" => Some("txt"),
        "application/msword" => Some("doc"),
        "application/vnd.ms-excel" => Some("xls"),
        "application/vnd.ms-powerpoint" => Some("ppt"),
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => Some("docx"),
        "application/vnd.ms-word.document.macroenabled.12" => Some("docm"),
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => Some("xlsx"),
        "application/vnd.ms-excel.sheet.macroenabled.12" => Some("xlsm"),
        "application/vnd.ms-excel.sheet.binary.macroenabled.12" => Some("xlsb"),
        "application/vnd.openxmlformats-officedocument.presentationml.presentation" => Some("pptx"),
        "application/vnd.ms-powerpoint.presentation.macroenabled.12" => Some("pptm"),
        "application/vnd.openxmlformats-officedocument.presentationml.slideshow" => Some("ppsx"),
        "application/epub+zip" => Some("epub"),
        "application/vnd.oasis.opendocument.text" => Some("odt"),
        "application/vnd.oasis.opendocument.spreadsheet" => Some("ods"),
        "application/vnd.oasis.opendocument.presentation" => Some("odp"),
        "application/rtf" | "text/rtf" | "application/x-rtf" => Some("rtf"),
        "message/rfc822" => Some("eml"),
        "text/csv" | "application/csv" => Some("csv"),
        "text/tab-separated-values" => Some("tsv"),
        "text/html" => Some("html"),
        _ => None,
    };
    let candidate_ext = (!name.is_empty() && !name.eq_ignore_ascii_case(&base_mime))
        .then(|| Path::new(name).extension().and_then(|e| e.to_str()))
        .flatten()
        .map(str::to_ascii_lowercase)
        .filter(|ext| {
            !ext.is_empty()
                && ext.len() <= 10
                && ext
                    .bytes()
                    .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
        });
    if let Some(ext) = candidate_ext {
        let name_type = file_type(&format!("file.{ext}"), "application/octet-stream");
        let combined = file_type(name, mime);
        let compatible = match (combined, name_type) {
            (Some(c), Some(n)) => c == n,
            (None, _) => canonical_for_mime.is_none(),
            (Some(_), None) => canonical_for_mime.is_none(),
        };
        if compatible {
            return ext;
        }
    }
    if let Some(ext) = canonical_for_mime {
        return ext.to_owned();
    }
    match file_type(name, mime) {
        Some(FileType::Pdf) => "pdf",
        Some(FileType::Jpeg) => "jpg",
        Some(FileType::Png) => "png",
        Some(FileType::WebP) => "webp",
        Some(FileType::Gif) => "gif",
        Some(FileType::Text) => "txt",
        Some(FileType::Document) | None => "bin",
    }
    .to_owned()
}

/// Build the reserved raw attachment filename (`att_<id>.<ext>`).
pub fn raw_attachment_filename(id: &str, name: &str, mime: &str) -> Option<String> {
    valid_id(id).then(|| format!("{RAW_PREFIX}{id}.{}", raw_attachment_ext(name, mime)))
}

const FILES: [&str; 4] = [
    "document_transcript.md",
    "note_transcript.md",
    "image_transcript.md",
    "screenshot_transcript.md",
];

/// Map a published item transcript basename to its canonical owner-UI kind token.
pub fn transcript_kind(file_name: &str) -> Option<&'static str> {
    match file_name {
        "document_transcript.md" => Some("documents"),
        "note_transcript.md" => Some("notes"),
        "image_transcript.md" => Some("photos"),
        "screenshot_transcript.md" => Some("screenshots"),
        _ => None,
    }
}

/// Return the ID and transcript filename for day-rooted or chronicle-relative paths.
pub fn coordinate(relative: &str) -> Option<(&str, &str)> {
    let mut parts = relative
        .strip_prefix("chronicle/")
        .unwrap_or(relative)
        .split('/');
    let day = parts.next()?;
    let stream = parts.next()?;
    let segment = parts.next()?;
    let items = parts.next()?;
    let id = parts.next()?;
    let file = parts.next()?;
    (parts.next().is_none()
        && attachment_stream(stream)
        && items == ITEMS_DIR
        && crate::segment::is_date_key(day)
        && crate::segment::segment_key(segment).as_deref() == Some(segment)
        && valid_id(id)
        && FILES.contains(&file))
    .then_some((id, file))
}

fn is_attachment_segment_dir(segment: &Path) -> bool {
    segment
        .parent()
        .and_then(Path::file_name)
        .and_then(|stream| stream.to_str())
        .is_some_and(attachment_stream)
}

fn read_regular_bounded(path: &Path, max_bytes: usize) -> Option<Vec<u8>> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > max_bytes as u64 {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    (bytes.len() <= max_bytes).then_some(bytes)
}

fn item_dir_regular(segment: &Path, id: &str) -> Option<PathBuf> {
    if !valid_id(id) || !is_attachment_segment_dir(segment) {
        return None;
    }
    let items = segment.join(ITEMS_DIR);
    let dir = items.join(id);
    (fs::symlink_metadata(&items).ok()?.is_dir() && fs::symlink_metadata(&dir).ok()?.is_dir())
        .then_some(dir)
}

/// Return only complete, unambiguous item publications. A staging directory or a
/// symlink at any item level is invisible, including to a reader following a saved ID.
pub fn published_item(segment: &Path, id: &str) -> Option<PathBuf> {
    let dir = item_dir_regular(segment, id)?;
    let mut files = FILES
        .iter()
        .map(|name| dir.join(name))
        .filter(|p| fs::symlink_metadata(p).is_ok_and(|meta| meta.is_file()));
    let file = files.next()?;
    files.next().is_none().then_some(file)
}

/// Return all non-symlink regular `att_<id>.<ext>` files directly under `segment`, sorted.
pub fn find_all_raw_attachments(segment: &Path, id: &str) -> Vec<PathBuf> {
    if !valid_id(id) || !is_attachment_segment_dir(segment) {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(segment) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if parse_raw_attachment_name(name_str).is_some_and(|(parsed, _)| parsed == id) {
            let path = entry.path();
            if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Return the first regular non-symlink `att_<id>.<ext>` file directly under `segment`.
pub fn find_raw_attachment(segment: &Path, id: &str) -> Option<PathBuf> {
    find_all_raw_attachments(segment, id).into_iter().next()
}

/// Return the retained original for `id`: legacy `items/<id>/original.bin` if it is a
/// regular non-symlink file, otherwise the retained regular `att_<id>.<ext>` in `segment`.
pub fn original_path(segment: &Path, id: &str) -> Option<PathBuf> {
    if let Some(dir) = item_dir_regular(segment, id) {
        let legacy = dir.join("original.bin");
        if fs::symlink_metadata(&legacy).is_ok_and(|meta| meta.is_file()) {
            return Some(legacy);
        }
    }
    find_raw_attachment(segment, id)
}

/// Read `items/<id>/input.json` (regular non-symlink, bounded).
pub fn read_input(segment: &Path, id: &str) -> Option<AttachmentInput> {
    let dir = item_dir_regular(segment, id)?;
    let bytes = read_regular_bounded(&dir.join(INPUT_FILE), MAX_SIDECAR_BYTES)?;
    serde_json::from_slice(&bytes).ok()
}

/// Whether `items/<id>/input.json` exists as a regular file.
pub fn has_input_file(segment: &Path, id: &str) -> bool {
    item_dir_regular(segment, id)
        .and_then(|dir| fs::symlink_metadata(dir.join(INPUT_FILE)).ok())
        .is_some_and(|meta| meta.is_file())
}

/// Read `items/<id>/state.json` (regular non-symlink, bounded).
pub fn read_state(segment: &Path, id: &str) -> Option<AttachmentStateRecord> {
    let dir = item_dir_regular(segment, id)?;
    let bytes = read_regular_bounded(&dir.join(STATE_FILE), MAX_SIDECAR_BYTES)?;
    serde_json::from_slice(&bytes).ok()
}

/// Read and validate `items/<id>/ref.json` (regular non-symlink, bounded).
pub fn read_ref(segment: &Path, id: &str) -> Option<AttachmentRef> {
    let dir = item_dir_regular(segment, id)?;
    let bytes = read_regular_bounded(&dir.join(REF_FILE), 4096)?;
    let pointer: AttachmentRef = serde_json::from_slice(&bytes).ok()?;
    (crate::segment::is_date_key(&pointer.day)
        && crate::segment::segment_key(&pointer.segment).as_deref()
            == Some(pointer.segment.as_str()))
    .then_some(pointer)
}

/// Key for legacy pre-attachment Phase 1 rows inside `items/index.json`.
/// `raw_index` is the 0-based index in the raw JSON array in `conversation_transcript.jsonl`,
/// before any blank-name filtering.
pub fn phase1_index_key(sent_key: &str, is_reply_to: bool, raw_index: usize) -> String {
    let side = if is_reply_to { "reply_to" } else { "own" };
    format!("{sent_key}:{side}:{raw_index}")
}

/// Read `items/index.json` mapping legacy Phase 1 `(sent_key, side, raw_index)` to `attachment_id`.
pub fn read_phase1_index(segment: &Path) -> BTreeMap<String, String> {
    if !is_attachment_segment_dir(segment) {
        return BTreeMap::new();
    }
    let items = segment.join(ITEMS_DIR);
    if !fs::symlink_metadata(&items).is_ok_and(|meta| meta.is_dir()) {
        return BTreeMap::new();
    }
    let Some(bytes) = read_regular_bounded(&items.join(INDEX_FILE), MAX_INDEX_BYTES) else {
        return BTreeMap::new();
    };
    let Ok(parsed) = serde_json::from_slice::<BTreeMap<String, String>>(&bytes) else {
        return BTreeMap::new();
    };
    parsed.into_iter().filter(|(_, id)| valid_id(id)).collect()
}

/// True when `id` has a durable terminal outcome in `segment`.
/// A pre-commit `state: "ready"` without a published transcript is NOT settled.
pub fn is_settled(segment: &Path, id: &str) -> bool {
    published_item(segment, id).is_some()
        || read_state(segment, id).is_some_and(|st| st.settled && st.state != "ready")
}

/// Whether `att_<id>.<ext>` must be kept after settlement.
/// Fails safe to `true` when neither `state.json` nor `input.json` records a preference
/// so crash recovery never unlinks a retained original.
pub fn keep_original(segment: &Path, id: &str) -> bool {
    read_state(segment, id)
        .and_then(|st| st.keep_original)
        .or_else(|| read_input(segment, id).map(|input| input.keep_original))
        .unwrap_or(true)
}

/// True when `segment` directly holds a published transcript, state file, or raw file for `id`.
pub fn has_local_item_artifact(segment: &Path, id: &str) -> bool {
    published_item(segment, id).is_some()
        || read_state(segment, id).is_some()
        || find_raw_attachment(segment, id).is_some()
}

/// Whether a Sense invocation on raw `file` is allowed to finish cleanly (exit 0 / skip).
/// Distinguishes concurrent mailbox/segment deletion from silent handler data loss where
/// `att_<id>.<ext>` vanished while `items/<id>/input.json` remained unsettled.
pub fn raw_attachment_is_complete(file: &Path) -> bool {
    let Some((id, _)) = file
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(parse_raw_attachment_name)
    else {
        return false;
    };
    let Some(segment) = file.parent() else {
        return false;
    };
    if !is_attachment_segment_dir(segment) {
        return false;
    }
    if !live_parent(segment) {
        return true;
    }
    let raw_missing =
        fs::symlink_metadata(file).is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
    if is_settled(segment, id) {
        keep_original(segment, id) || raw_missing
    } else {
        raw_missing && !has_input_file(segment, id)
    }
}

/// Partition regular (non-symlink) `att_<64hex>.<ext>` files under `segment`.
/// Any unsettled file whose `state.json` is absent, corrupt, pre-commit `ready` without
/// a published transcript, or lacks an explicit waiting state defaults into `unread`
/// (immediately due) so no raw file can be stranded.
pub fn pending_raw_attachments(segment: &Path) -> PendingRawAttachments {
    let mut out = PendingRawAttachments::default();
    if !is_attachment_segment_dir(segment) || !live_parent(segment) {
        return out;
    }
    let Ok(entries) = fs::read_dir(segment) else {
        return out;
    };
    let mut raws: Vec<(String, String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        let Some((id, _)) = parse_raw_attachment_name(name_str) else {
            continue;
        };
        let path = entry.path();
        if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) {
            continue;
        }
        raws.push((name_str.to_owned(), id.to_owned(), path));
    }
    raws.sort_by(|a, b| a.0.cmp(&b.0));

    for (file_name, id, path) in raws {
        if is_settled(segment, &id) {
            if !keep_original(segment, &id) {
                out.needs_cleanup.push(PendingRawAttachment {
                    id,
                    file_name,
                    path,
                    wait: None,
                    retry_after: None,
                    thinking_off: false,
                    pdf_worker_missing: false,
                });
            }
            continue;
        }
        if let Some(st) = read_state(segment, &id) {
            let wait = st.wait.as_deref();
            let transient_exceeded = wait == Some("transient")
                && (st.backoff_step.unwrap_or(0) >= TRANSIENT_THINKING_BLOCK_STEPS
                    || st.vision_refusals.unwrap_or(0) >= TRANSIENT_THINKING_BLOCK_STEPS);
            if matches!(wait, Some("blocked" | "reader")) || transient_exceeded {
                out.waiting.push(PendingRawAttachment {
                    id,
                    file_name,
                    path,
                    wait: st.wait,
                    retry_after: st.retry_after,
                    thinking_off: st.thinking_off.unwrap_or(false),
                    pdf_worker_missing: st.pdf_worker_missing.unwrap_or(false),
                });
                continue;
            }
            if wait == Some("transient") {
                out.unread.push(PendingRawAttachment {
                    id,
                    file_name,
                    path,
                    wait: st.wait,
                    retry_after: st.retry_after,
                    thinking_off: false,
                    pdf_worker_missing: false,
                });
                continue;
            }
        }
        out.unread.push(PendingRawAttachment {
            id,
            file_name,
            path,
            wait: None,
            retry_after: None,
            thinking_off: false,
            pdf_worker_missing: false,
        });
    }
    out
}

/// True when `segment` has at least one unread attachment currently withholding thinking.
pub fn has_unread_blocking_attachments(segment: &Path) -> bool {
    !pending_raw_attachments(segment).unread.is_empty()
}

/// Resolved host location for an attachment referenced from `(day, segment)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedItemHost {
    pub id: String,
    pub day: String,
    pub segment: String,
    pub via_ref: bool,
}

fn valid_segment_coords(day: &str, segment: &str) -> bool {
    crate::segment::is_date_key(day)
        && crate::segment::segment_key(segment).as_deref() == Some(segment)
}

fn segment_dir(root: &Path, stream: &str, day: &str, segment: &str) -> Option<PathBuf> {
    valid_segment_coords(day, segment)
        .then(|| root.join("chronicle").join(day).join(stream).join(segment))
}

/// Resolve the attachment occurrence ID from a transcript attachment entry or Phase 1 index fallback.
pub fn attachment_id_from_row<'a>(
    attachment: &'a Value,
    fallback_id: Option<&'a str>,
) -> Option<&'a str> {
    attachment
        .get("attachment_id")
        .and_then(Value::as_str)
        .filter(|id| valid_id(id))
        .or_else(|| {
            attachment
                .get("item_ref")
                .and_then(Value::as_str)
                .filter(|id| valid_id(id))
        })
        .or_else(|| fallback_id.filter(|id| valid_id(id)))
}

/// Resolve the authoritative host segment for an attachment:
/// 1. `items/<id>/ref.json` pointer (if present and valid),
/// 2. local artifact presence (`published_item`, `state.json`, or regular `att_<id>.<ext>`)
///    so a promoted legacy secondary never dangles at its former deleted host,
/// 3. legacy `item_day`/`item_segment` when `item_ref == id` (complete pair only),
/// 4. local `(day, segment)`.
pub fn resolve_item_host(
    root: &Path,
    day: &str,
    segment: &str,
    attachment: &Value,
    fallback_id: Option<&str>,
) -> Option<ResolvedItemHost> {
    resolve_host_in(root, "import.email", day, segment, attachment, fallback_id)
}

fn resolve_host_in(
    root: &Path,
    stream: &str,
    day: &str,
    segment: &str,
    attachment: &Value,
    fallback_id: Option<&str>,
) -> Option<ResolvedItemHost> {
    let id = attachment_id_from_row(attachment, fallback_id)?;
    let local_dir = segment_dir(root, stream, day, segment)?;
    if let Some(pointer) = read_ref(&local_dir, id) {
        return Some(ResolvedItemHost {
            id: id.to_owned(),
            day: pointer.day,
            segment: pointer.segment,
            via_ref: true,
        });
    }
    if has_local_item_artifact(&local_dir, id) {
        return Some(ResolvedItemHost {
            id: id.to_owned(),
            day: day.to_owned(),
            segment: segment.to_owned(),
            via_ref: false,
        });
    }
    if attachment.get("item_ref").and_then(Value::as_str) == Some(id) {
        match (attachment.get("item_day"), attachment.get("item_segment")) {
            (Some(d), Some(s)) => {
                let d = d.as_str()?;
                let s = s.as_str()?;
                if !valid_segment_coords(d, s) {
                    return None;
                }
                return Some(ResolvedItemHost {
                    id: id.to_owned(),
                    day: d.to_owned(),
                    segment: s.to_owned(),
                    via_ref: false,
                });
            }
            (None, None) => {}
            _ => return None,
        }
    }
    Some(ResolvedItemHost {
        id: id.to_owned(),
        day: day.to_owned(),
        segment: segment.to_owned(),
        via_ref: false,
    })
}

/// Derive live owner-visible attachment fields from the filesystem, falling back to
/// stored transcript-row fields for legacy items and unselected attachments.
/// Always emits `attachment_id` when resolved (including upgraded Phase 1 rows), and
/// strips stale `item_ref`/`item_day`/`item_segment` whenever derived `state != "ready"`.
pub fn derive_attachment_state(
    root: &Path,
    day: &str,
    segment: &str,
    row: &Value,
    fallback_id: Option<&str>,
) -> Map<String, Value> {
    attachment_state_in(root, "import.email", day, segment, row, fallback_id)
}

/// A post picture's live state, in the fields an email attachment has.
pub fn derive_picture_state(
    root: &Path,
    stream: &str,
    day: &str,
    segment: &str,
    picture: &SegmentPicture,
) -> Map<String, Value> {
    let row = serde_json::to_value(picture).unwrap_or_default();
    attachment_state_in(root, stream, day, segment, &row, None)
}

/// [`derive_attachment_state`] for any stream whose messages have attachments.
pub fn attachment_state_in(
    root: &Path,
    stream: &str,
    day: &str,
    segment: &str,
    row: &Value,
    fallback_id: Option<&str>,
) -> Map<String, Value> {
    let mut map = row.as_object().cloned().unwrap_or_default();
    let Some(host) = resolve_host_in(root, stream, day, segment, row, fallback_id) else {
        return map;
    };
    map.insert("attachment_id".into(), Value::String(host.id.clone()));
    let Some(host_dir) = segment_dir(root, stream, &host.day, &host.segment) else {
        return map;
    };
    let legacy_published = row.get("item_ref").and_then(Value::as_str) == Some(host.id.as_str());
    let host_live = live_parent(&host_dir);
    let derived_state = if !host_live {
        if host.via_ref || legacy_published {
            Some("removed".to_owned())
        } else {
            None
        }
    } else if let Some(path) = published_item(&host_dir, &host.id) {
        map.insert("state".into(), Value::String("ready".into()));
        map.insert("item_ref".into(), Value::String(host.id.clone()));
        map.insert("item_day".into(), Value::String(host.day.clone()));
        map.insert("item_segment".into(), Value::String(host.segment.clone()));
        if let Some(kind) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(transcript_kind)
        {
            map.insert("kind".into(), Value::String(kind.to_owned()));
        }
        let partial = read_state(&host_dir, &host.id)
            .and_then(|st| st.partial)
            .or_else(|| row.get("partial").and_then(Value::as_bool))
            .unwrap_or(false);
        map.insert("partial".into(), Value::Bool(partial));
        map.remove("wait");
        map.remove("thinking_off");
        map.remove("pdf_worker_missing");
        return map;
    } else if let Some(st) = read_state(&host_dir, &host.id).filter(|st| st.state != "ready") {
        if st.state == "pending" {
            if let Some(wait) = st.wait {
                map.insert("wait".into(), Value::String(wait));
            } else {
                map.remove("wait");
            }
            if st.thinking_off == Some(true) {
                map.insert("thinking_off".into(), Value::Bool(true));
            } else {
                map.remove("thinking_off");
            }
            if st.pdf_worker_missing == Some(true) {
                map.insert("pdf_worker_missing".into(), Value::Bool(true));
            } else {
                map.remove("pdf_worker_missing");
            }
        }
        Some(st.state)
    } else if find_raw_attachment(&host_dir, &host.id).is_some() {
        Some("pending".to_owned())
    } else if host.via_ref || legacy_published {
        Some("removed".to_owned())
    } else {
        None
    };

    if let Some(state) = derived_state {
        map.insert("state".into(), Value::String(state));
    }
    if map.get("state").and_then(Value::as_str) != Some("pending") {
        map.remove("wait");
        map.remove("thinking_off");
        map.remove("pdf_worker_missing");
    }
    if map.get("state").and_then(Value::as_str) != Some("ready") {
        map.remove("item_ref");
        map.remove("item_day");
        map.remove("item_segment");
    }
    map
}

/// Resolve published item origin `(host_day, host_segment, id)` for MCP forward/back-links,
/// supporting immutable `attachment_id` rows, shared-parent `ref.json`, promoted legacy
/// secondaries, and upgraded Phase 1 `items/index.json` rows.
pub fn resolve_item_origin(
    root: &Path,
    stream: &str,
    day: &str,
    segment: &str,
    attachment: &Value,
    fallback_id: Option<&str>,
) -> Option<(String, String, String)> {
    let host = resolve_host_in(root, stream, day, segment, attachment, fallback_id)?;
    let host_dir = segment_dir(root, stream, &host.day, &host.segment)?;
    (live_parent(&host_dir) && published_item(&host_dir, &host.id).is_some()).then_some((
        host.day,
        host.segment,
        host.id,
    ))
}

/// An exchange with readable turns and no committed or staged owner deletion.
pub fn live_parent(segment: &Path) -> bool {
    let Some(name) = segment.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let staged = segment.with_file_name(format!("{}{name}", crate::segment::STAGED_REMOVAL_PREFIX));
    let missing = |p| fs::symlink_metadata(p).is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
    let parent_record = parent_record(
        segment
            .parent()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str()),
    );
    fs::symlink_metadata(segment).is_ok_and(|m| m.is_dir())
        && fs::symlink_metadata(segment.join(parent_record)).is_ok_and(|m| m.is_file())
        && missing(segment.join("tombstone.json"))
        && missing(staged)
}

pub fn list(segment: &Path) -> io::Result<Vec<PathBuf>> {
    if !is_attachment_segment_dir(segment) || !live_parent(segment) {
        return Ok(Vec::new());
    }
    let items = segment.join(ITEMS_DIR);
    match fs::symlink_metadata(&items) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
        Ok(meta) if !meta.is_dir() => return Ok(Vec::new()),
        _ => {}
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(items)? {
        let entry = entry?;
        if let Some(path) = entry
            .file_name()
            .to_str()
            .and_then(|id| published_item(segment, id))
        {
            paths.push(path)
        }
    }
    paths.sort();
    Ok(paths)
}

/// Resolve only a live, unambiguously published typed item. The source segment tombstone
/// governs retained typed outputs even while the index is catching up.
pub fn is_published_path(path: &Path, rel: &str) -> bool {
    let Some((id, _)) = coordinate(rel) else {
        return false;
    };
    let Some(segment) = path.ancestors().nth(3) else {
        return false;
    };
    live_parent(segment) && published_item(segment, id).as_deref() == Some(path)
}

/// Read through the journal's no-follow, bounded file reader.
pub fn read_file(root: &Path, rel: &str, maximum: usize) -> Option<Vec<u8>> {
    let root = solstone_core_journal_io::JournalRoot::open(root).ok()?;
    solstone_core_journal_io::read_relative_file_bounded(&root, Path::new(rel), maximum)
        .ok()?
        .map(|o| o.bytes)
}

/// Coordinates for an item attached to a particular turn, including a parent
/// already processed through another reply. Never follow a partial coordinate.
pub fn item_origin<'a>(
    attachment: &'a Value,
    day: &'a str,
    segment: &'a str,
) -> Option<(&'a str, &'a str, &'a str)> {
    let id = attachment.get("item_ref")?.as_str()?;
    let (day, segment) = match (attachment.get("item_day"), attachment.get("item_segment")) {
        (None, None) => (day, segment),
        (Some(day), Some(segment)) => (day.as_str()?, segment.as_str()?),
        _ => return None,
    };
    (valid_id(id) && valid_segment_coords(day, segment)).then_some((day, segment, id))
}

pub(super) const fn spec(pattern: &'static str, kind: Kind) -> super::FilePattern {
    use super::*;
    FilePattern {
        pattern,
        root: PatternRoot::DayRooted,
        format: FileFormat::Content(Family::Markdown),
        classification: ContentResolution::Indexed(Family::Markdown),
        disposition: IndexDisposition::Admitted {
            // The durable classification table stores its historical bucket.
            // Effective search and fetch grants come from the settled kind.
            category: AdmittedCategory::Transcripts,
            basis: ScopeBasis::SegmentAssigned,
        },
        kind: KindAssignment::Settled(kind),
        unit: ContentUnit::Segment,
        offered_to: OfferedTo::SEARCH_DASHBOARD_AGENT_TALENTS,
        condition: FileCondition::Path,
        segment: None,
    }
}

#[cfg(test)]
mod scope_e_tests {
    use super::*;
    use crate::content::{
        AdmittedCategory, ContentResolution, FileFormat, IndexDisposition, KindAssignment,
        OfferedTo, file_spec, kinds::segment_file_permission,
    };
    use serde_json::json;

    #[test]
    fn every_stream_with_attachments_holds_private_items() {
        let bluesky = format!("import.bluesky.{}", "a".repeat(64));
        for stream in [
            "import.email",
            "import.facebook",
            "import.instagram",
            "import.facebook_messenger.0123456789ab",
            &bluesky,
        ] {
            assert!(attachment_stream(stream), "{stream}");
            assert!(holds_private_items(stream), "{stream}");
            assert!(
                holds_private_items(&stream.to_ascii_uppercase()),
                "{stream}"
            );
        }
        // A post is thought about without waiting for its pictures.
        assert!(!thinking_waits_for_attachments(&bluesky));
        for stream in ["photos", "import.image", "default", "import.bluesky.short"] {
            assert!(!holds_private_items(stream), "{stream}");
        }
    }

    fn mk_seg(root: &Path, day: &str, seg: &str) -> PathBuf {
        let dir = root
            .join("chronicle")
            .join(day)
            .join("import.email")
            .join(seg);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        dir
    }

    fn write_state(seg: &Path, id: &str, rec: &AttachmentStateRecord) {
        let dir = seg.join(ITEMS_DIR).join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(STATE_FILE), serde_json::to_vec(rec).unwrap()).unwrap();
    }

    fn write_input(seg: &Path, id: &str, keep_original: bool) {
        let dir = seg.join(ITEMS_DIR).join(id);
        fs::create_dir_all(&dir).unwrap();
        let input = AttachmentInput {
            name: "doc.pdf".into(),
            mime: "application/pdf".into(),
            keep_original,
        };
        fs::write(dir.join(INPUT_FILE), serde_json::to_vec(&input).unwrap()).unwrap();
    }

    #[test]
    fn raw_attachment_names_extensions_kinds_and_content_classification() {
        let id = "a1".repeat(32);
        let lower = format!("att_{id}.pdf");
        let upper = format!("ATT_{}.JPG", "A1".repeat(32));
        assert_eq!(
            parse_raw_attachment_name(&lower),
            Some((id.as_str(), "pdf"))
        );
        assert_eq!(parse_raw_attachment_name(&upper), None);
        assert!(is_raw_attachment_name_ci(&lower));
        assert!(is_raw_attachment_name_ci(&upper));
        assert_eq!(parse_raw_attachment_name("att_short.pdf"), None);
        assert_eq!(parse_raw_attachment_name(&format!("att_{id}.")), None);
        assert_eq!(
            parse_raw_attachment_name(&format!("att_{id}.toolongext12")),
            None
        );

        assert_eq!(raw_attachment_ext("photo.JPEG", "image/jpeg"), "jpeg");
        assert_eq!(raw_attachment_ext("report", "application/pdf"), "pdf");
        assert_eq!(raw_attachment_ext("bad.exe", "application/pdf"), "pdf");
        assert_eq!(
            raw_attachment_ext("weird", "application/octet-stream"),
            "bin"
        );

        assert_eq!(transcript_kind("document_transcript.md"), Some("documents"));
        assert_eq!(transcript_kind("note_transcript.md"), Some("notes"));
        assert_eq!(transcript_kind("image_transcript.md"), Some("photos"));
        assert_eq!(
            transcript_kind("screenshot_transcript.md"),
            Some("screenshots")
        );

        for ext in ["jpg", "png", "pdf", "bin"] {
            let rel = format!("20261206/import.email/101600_0/att_{id}.{ext}");
            let pat = file_spec(&rel).expect("raw email attachment must match rule");
            assert_eq!(pat.format, FileFormat::NotContent);
            assert_eq!(pat.classification, ContentResolution::Unrecognized);
            assert_eq!(pat.disposition, IndexDisposition::Excluded);
            assert_eq!(pat.kind, KindAssignment::NotContent);
            assert_eq!(pat.offered_to, OfferedTo::NONE);
        }

        let item_rel = |file| format!("20261206/import.email/101600_0/items/{id}/{file}");
        assert_eq!(
            segment_file_permission(&item_rel("screenshot_transcript.md")),
            AdmittedCategory::ScreenText
        );
        assert_eq!(
            segment_file_permission(&item_rel("image_transcript.md")),
            AdmittedCategory::Photos
        );
        assert_eq!(
            segment_file_permission(&item_rel("document_transcript.md")),
            AdmittedCategory::Documents
        );
        assert_eq!(
            segment_file_permission(&item_rel("note_transcript.md")),
            AdmittedCategory::Notes
        );
    }

    #[test]
    fn pending_raw_attachments_partitions_exhaustively_and_ignores_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let seg = mk_seg(tmp.path(), "20261206", "101600_0");

        let id_new = "01".repeat(32);
        fs::write(seg.join(format!("att_{id_new}.pdf")), b"x").unwrap();

        let id_corrupt = "02".repeat(32);
        fs::write(seg.join(format!("att_{id_corrupt}.pdf")), b"x").unwrap();
        fs::create_dir_all(seg.join(ITEMS_DIR).join(&id_corrupt)).unwrap();
        fs::write(seg.join(ITEMS_DIR).join(&id_corrupt).join(STATE_FILE), b"{").unwrap();

        // Crashed pre-commit state: "ready" without *_transcript.md must stay unread.
        let id_precommit = "03".repeat(32);
        fs::write(seg.join(format!("att_{id_precommit}.pdf")), b"x").unwrap();
        write_state(
            &seg,
            &id_precommit,
            &AttachmentStateRecord {
                state: "ready".into(),
                settled: true,
                ..Default::default()
            },
        );

        let id_transient_unread = "04".repeat(32);
        fs::write(seg.join(format!("att_{id_transient_unread}.jpg")), b"x").unwrap();
        write_state(
            &seg,
            &id_transient_unread,
            &AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("transient".into()),
                backoff_step: Some(2),
                ..Default::default()
            },
        );

        let id_transient_wait = "05".repeat(32);
        fs::write(seg.join(format!("att_{id_transient_wait}.jpg")), b"x").unwrap();
        write_state(
            &seg,
            &id_transient_wait,
            &AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("transient".into()),
                backoff_step: Some(3),
                ..Default::default()
            },
        );

        let id_vision_wait = "06".repeat(32);
        fs::write(seg.join(format!("att_{id_vision_wait}.jpg")), b"x").unwrap();
        write_state(
            &seg,
            &id_vision_wait,
            &AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("transient".into()),
                vision_refusals: Some(3),
                ..Default::default()
            },
        );

        let id_blocked = "07".repeat(32);
        fs::write(seg.join(format!("att_{id_blocked}.jpg")), b"x").unwrap();
        write_state(
            &seg,
            &id_blocked,
            &AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("blocked".into()),
                thinking_off: Some(true),
                ..Default::default()
            },
        );

        let id_reader = "08".repeat(32);
        fs::write(seg.join(format!("att_{id_reader}.pdf")), b"x").unwrap();
        write_state(
            &seg,
            &id_reader,
            &AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("reader".into()),
                pdf_worker_missing: Some(true),
                ..Default::default()
            },
        );

        let id_cleanup = "09".repeat(32);
        fs::write(seg.join(format!("att_{id_cleanup}.pdf")), b"x").unwrap();
        write_state(
            &seg,
            &id_cleanup,
            &AttachmentStateRecord {
                state: "encrypted".into(),
                settled: true,
                keep_original: Some(false),
                ..Default::default()
            },
        );

        let id_kept = "0a".repeat(32);
        fs::write(seg.join(format!("att_{id_kept}.pdf")), b"x").unwrap();
        write_state(
            &seg,
            &id_kept,
            &AttachmentStateRecord {
                state: "ready".into(),
                settled: true,
                keep_original: Some(true),
                ..Default::default()
            },
        );
        fs::write(
            seg.join(ITEMS_DIR)
                .join(&id_kept)
                .join("document_transcript.md"),
            "# ok\n",
        )
        .unwrap();

        // Fail-safe: settled transcript with BOTH state.json and input.json absent keeps original.
        let id_failsafe = "0b".repeat(32);
        fs::write(seg.join(format!("att_{id_failsafe}.pdf")), b"x").unwrap();
        fs::create_dir_all(seg.join(ITEMS_DIR).join(&id_failsafe)).unwrap();
        fs::write(
            seg.join(ITEMS_DIR)
                .join(&id_failsafe)
                .join("document_transcript.md"),
            "# ok\n",
        )
        .unwrap();
        assert!(keep_original(&seg, &id_failsafe));

        #[cfg(unix)]
        {
            let target = tmp.path().join("outside.pdf");
            fs::write(&target, b"secret").unwrap();
            let id_sym = "0c".repeat(32);
            std::os::unix::fs::symlink(&target, seg.join(format!("att_{id_sym}.pdf"))).unwrap();
        }

        let pending = pending_raw_attachments(&seg);
        let ids = |v: &[PendingRawAttachment]| -> Vec<String> {
            v.iter().map(|e| e.id.clone()).collect()
        };
        assert_eq!(
            ids(&pending.unread),
            vec![id_new, id_corrupt, id_precommit, id_transient_unread]
        );
        assert_eq!(
            ids(&pending.waiting),
            vec![id_transient_wait, id_vision_wait, id_blocked, id_reader]
        );
        assert_eq!(ids(&pending.needs_cleanup), vec![id_cleanup]);
    }

    #[test]
    fn raw_attachment_is_complete_guards_silent_loss_and_allows_concurrent_deletion() {
        let tmp = tempfile::tempdir().unwrap();
        let seg = mk_seg(tmp.path(), "20261206", "101600_0");
        let id = "11".repeat(32);
        let raw = seg.join(format!("att_{id}.pdf"));

        // Unsettled with raw present -> incomplete.
        write_input(&seg, &id, false);
        fs::write(&raw, b"pdf").unwrap();
        assert!(!raw_attachment_is_complete(&raw));

        // Silent-loss negative twin: raw vanished while unsettled and input.json remains -> FALSE.
        fs::remove_file(&raw).unwrap();
        assert!(!raw_attachment_is_complete(&raw));

        // Concurrent deletion twin: both raw and input.json gone -> TRUE.
        fs::remove_dir_all(seg.join(ITEMS_DIR).join(&id)).unwrap();
        assert!(raw_attachment_is_complete(&raw));

        // Settled with !keep_original still holding raw -> FALSE until unlinked.
        fs::write(&raw, b"pdf").unwrap();
        write_state(
            &seg,
            &id,
            &AttachmentStateRecord {
                state: "encrypted".into(),
                settled: true,
                keep_original: Some(false),
                ..Default::default()
            },
        );
        assert!(!raw_attachment_is_complete(&raw));
        fs::remove_file(&raw).unwrap();
        assert!(raw_attachment_is_complete(&raw));

        // Settled with keep_original == true holding raw -> TRUE.
        fs::write(&raw, b"pdf").unwrap();
        write_state(
            &seg,
            &id,
            &AttachmentStateRecord {
                state: "encrypted".into(),
                settled: true,
                keep_original: Some(true),
                ..Default::default()
            },
        );
        assert!(raw_attachment_is_complete(&raw));

        // Tombstoned parent -> TRUE even if unsettled raw remains.
        let id2 = "22".repeat(32);
        let raw2 = seg.join(format!("att_{id2}.pdf"));
        fs::write(&raw2, b"pdf").unwrap();
        fs::write(seg.join("tombstone.json"), b"{}").unwrap();
        assert!(raw_attachment_is_complete(&raw2));
    }

    #[test]
    fn derive_attachment_state_and_origin_handle_all_kinds_legacy_removal_promoted_secondary_and_phase1()
     {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let s1 = mk_seg(root, "20261206", "101600_0");
        let s2 = mk_seg(root, "20261206", "102000_0");

        // All 4 published kinds.
        for (i, (file, kind)) in [
            ("document_transcript.md", "documents"),
            ("note_transcript.md", "notes"),
            ("image_transcript.md", "photos"),
            ("screenshot_transcript.md", "screenshots"),
        ]
        .into_iter()
        .enumerate()
        {
            let id = format!("{:02x}", i + 1).repeat(32);
            let dir = s1.join(ITEMS_DIR).join(&id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(file), "# body\n").unwrap();
            let row = json!({
                "name": "file",
                "attachment_id": id,
                "state": "pending",
                "thoughts": 1,
            });
            let d = derive_attachment_state(root, "20261206", "101600_0", &row, None);
            assert_eq!(d["state"], "ready");
            assert_eq!(d["kind"], kind);
            assert_eq!(d["item_ref"], id);
            assert_eq!(d["item_day"], "20261206");
            assert_eq!(d["item_segment"], "101600_0");
            assert_eq!(d["partial"], false);
            assert_eq!(d["thoughts"], 1);
            assert_eq!(
                resolve_item_origin(root, "import.email", "20261206", "101600_0", &row, None),
                Some(("20261206".into(), "101600_0".into(), id))
            );
        }

        // Legacy "ready" removed on disk -> "removed" with item_ref/item_day/item_segment stripped.
        let gone_id = "aa".repeat(32);
        let legacy_ready = json!({
            "name": "old.pdf",
            "attachment_id": gone_id,
            "state": "ready",
            "item_ref": gone_id,
            "item_day": "20261206",
            "item_segment": "101600_0",
            "kind": "documents",
        });
        let removed = derive_attachment_state(root, "20261206", "101600_0", &legacy_ready, None);
        assert_eq!(removed["state"], "removed");
        assert!(!removed.contains_key("item_ref"));
        assert!(!removed.contains_key("item_day"));
        assert!(!removed.contains_key("item_segment"));

        // Promoted legacy secondary: local published item wins over stale item_day/item_segment.
        let promoted_id = "bb".repeat(32);
        let pdir = s2.join(ITEMS_DIR).join(&promoted_id);
        fs::create_dir_all(&pdir).unwrap();
        fs::write(pdir.join("document_transcript.md"), "# promoted\n").unwrap();
        let promoted_row = json!({
            "name": "shared.pdf",
            "state": "ready",
            "item_ref": promoted_id,
            "item_day": "20261201",
            "item_segment": "090000_0",
        });
        let pd = derive_attachment_state(root, "20261206", "102000_0", &promoted_row, None);
        assert_eq!(pd["state"], "ready");
        assert_eq!(pd["item_day"], "20261206");
        assert_eq!(pd["item_segment"], "102000_0");
        assert_eq!(
            resolve_item_origin(
                root,
                "import.email",
                "20261206",
                "102000_0",
                &promoted_row,
                None
            ),
            Some(("20261206".into(), "102000_0".into(), promoted_id))
        );

        // Phase 1 row with fallback_id always emits attachment_id.
        let p1_id = "cc".repeat(32);
        write_state(
            &s1,
            &p1_id,
            &AttachmentStateRecord {
                state: "too_large".into(),
                settled: false,
                ..Default::default()
            },
        );
        let p1_row = json!({"name": "big.pdf", "inline": false});
        let p1d = derive_attachment_state(root, "20261206", "101600_0", &p1_row, Some(&p1_id));
        assert_eq!(p1d["attachment_id"], p1_id);
        assert_eq!(p1d["state"], "too_large");

        // Legacy fallback without state.json or raw file preserves verbatim state.
        let legacy_unavail = json!({
            "name": "scan.pdf",
            "attachment_id": "dd".repeat(32),
            "state": "reader_unavailable",
        });
        let ud = derive_attachment_state(root, "20261206", "101600_0", &legacy_unavail, None);
        assert_eq!(ud["state"], "reader_unavailable");

        // ref.json pointing to deleted/tombstoned host -> "removed".
        let ref_id = "ee".repeat(32);
        let rdir = s2.join(ITEMS_DIR).join(&ref_id);
        fs::create_dir_all(&rdir).unwrap();
        fs::write(
            rdir.join(REF_FILE),
            serde_json::to_vec(&AttachmentRef {
                day: "20261201".into(),
                segment: "080000_0".into(),
            })
            .unwrap(),
        )
        .unwrap();
        let ref_row = json!({"name": "gone.pdf", "attachment_id": ref_id, "state": "pending"});
        let rd = derive_attachment_state(root, "20261206", "102000_0", &ref_row, None);
        assert_eq!(rd["state"], "removed");
        assert!(!rd.contains_key("item_ref"));

        // Pending wait metadata projects on pending and is stripped once settled.
        let wait_id = "ff".repeat(32);
        write_state(
            &s1,
            &wait_id,
            &AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("reader".into()),
                pdf_worker_missing: Some(true),
                ..Default::default()
            },
        );
        let wrow = json!({"name": "scan.pdf", "attachment_id": wait_id, "state": "pending"});
        let wd = derive_attachment_state(root, "20261206", "101600_0", &wrow, None);
        assert_eq!(wd["state"], "pending");
        assert_eq!(wd["wait"], "reader");
        assert_eq!(wd["pdf_worker_missing"], true);
        assert!(!wd.contains_key("thinking_off"));
        fs::write(
            s1.join(ITEMS_DIR)
                .join(&wait_id)
                .join("document_transcript.md"),
            "# done\n",
        )
        .unwrap();
        let wready = derive_attachment_state(root, "20261206", "101600_0", &wrow, None);
        assert_eq!(wready["state"], "ready");
        assert!(!wready.contains_key("wait"));
        assert!(!wready.contains_key("pdf_worker_missing"));
    }
}
