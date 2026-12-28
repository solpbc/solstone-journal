// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Process-local bounded in-memory caches for day overviews and thumbnails.
//!
//! Zero disk writes. All entries for a journal are cleared when that journal
//! retires via `inventory::drop_inventory`.

use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};

use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{JournalRoot, ObjectIdentity};

use crate::browser::DayOverview;
use crate::inventory::{FileStat, extract_file_stat};

const MAX_DAY_CACHE_ENTRIES: usize = 16;
const MAX_THUMB_CACHE_ENTRIES: usize = 256;
const MAX_THUMB_CACHE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DayFingerprint {
    pub(crate) revision: String,
    digest: [u8; 32],
}

#[derive(Clone)]
struct CachedDay {
    key: (ObjectIdentity, String),
    fingerprint: DayFingerprint,
    overview: Arc<DayOverview>,
}

#[derive(Default)]
struct DayCacheState {
    entries: VecDeque<CachedDay>,
}

static DAY_CACHE: LazyLock<Mutex<DayCacheState>> =
    LazyLock::new(|| Mutex::new(DayCacheState::default()));

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ThumbCacheKey {
    pub(crate) identity: ObjectIdentity,
    pub(crate) day: String,
    pub(crate) stream: String,
    pub(crate) key: String,
    pub(crate) file: String,
    pub(crate) stat: FileStat,
    pub(crate) width: u32,
}

#[derive(Clone)]
struct CachedThumb {
    key: ThumbCacheKey,
    bytes: Arc<Vec<u8>>,
}

#[derive(Default)]
struct ThumbCacheState {
    entries: VecDeque<CachedThumb>,
    total_bytes: usize,
}

static THUMB_CACHE: LazyLock<Mutex<ThumbCacheState>> =
    LazyLock::new(|| Mutex::new(ThumbCacheState::default()));

pub(crate) fn journal_identity(journal_root: &Path) -> Option<ObjectIdentity> {
    JournalRoot::open(journal_root).ok().map(|r| r.identity())
}

pub(crate) fn retire_journal(identity: ObjectIdentity) {
    {
        let mut cache = DAY_CACHE.lock().unwrap_or_else(|p| p.into_inner());
        cache.entries.retain(|entry| entry.key.0 != identity);
    }
    {
        let mut cache = THUMB_CACHE.lock().unwrap_or_else(|p| p.into_inner());
        cache.entries.retain(|entry| entry.key.identity != identity);
        cache.total_bytes = cache.entries.iter().map(|e| e.bytes.len()).sum();
    }
}

fn feed_stat(hasher: &mut Sha256, tag: &str, path: &Path) {
    hasher.update(tag.as_bytes());
    hasher.update([0]);
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                hasher.update(b"S");
            } else if meta.is_dir() {
                hasher.update(b"D");
            } else {
                hasher.update(b"F");
            }
            let stat = extract_file_stat(&meta);
            hasher.update(stat.len.to_le_bytes());
            hasher.update(stat.mtime.0.to_le_bytes());
            hasher.update(stat.mtime.1.to_le_bytes());
            hasher.update(stat.ctime.0.to_le_bytes());
            hasher.update(stat.ctime.1.to_le_bytes());
            hasher.update(stat.file_id.to_le_bytes());
        }
        Err(err) => {
            hasher.update(b"E");
            hasher.update(format!("{:?}", err.kind()).as_bytes());
        }
    }
    hasher.update([0xff]);
}

fn read_dir_sorted_hashed(
    hasher: &mut Sha256,
    tag: &str,
    dir: &Path,
) -> Vec<(String, std::path::PathBuf)> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) => {
            hasher.update(b"rd-err:");
            hasher.update(tag.as_bytes());
            hasher.update([0]);
            hasher.update(format!("{:?}", err.kind()).as_bytes());
            hasher.update([0xff]);
            return Vec::new();
        }
    };
    let mut items = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => {
                let name = entry.file_name().to_string_lossy().into_owned();
                items.push((name, entry.path()));
            }
            Err(err) => {
                hasher.update(b"rd-err:");
                hasher.update(tag.as_bytes());
                hasher.update([0]);
                hasher.update(format!("{:?}", err.kind()).as_bytes());
                hasher.update([0xff]);
                return Vec::new();
            }
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    items
}

/// Compute a live fingerprint covering rendering-relevant journal settings
/// (`owner_zone`), `chronicle/{day}/health/*`, every stream/segment directory
/// and direct segment file under `chronicle/{day}` (including
/// `talents/folder_activity.json`), plus every external input read during
/// `build_day_overview`: static stream classifications,
/// the language each recording waits for, `config/glow/received/<id>`, `facets/<slug>` (for every raw `owner_facet`,
/// resolved or not), and the Bluesky store when `import.bluesky.*` segments
/// exist. Mutable stat/last-seen fields on `streams/<stream>.json` and
/// unrelated keys in `config/journal.json` are excluded so live uploads on
/// today do not invalidate past days' revisions mid-browse.
pub(crate) fn compute_day_fingerprint(journal_root: &Path, day: &str) -> DayFingerprint {
    let mut hasher = Sha256::new();
    hasher.update(b"browser-day-v1:");
    hasher.update(day.as_bytes());
    hasher.update([0]);

    let owner_tz = solstone_core_journal_config::owner_zone(journal_root);
    hasher.update(b"tz:");
    hasher.update(owner_tz.iana_name().unwrap_or("UTC").as_bytes());
    hasher.update([0xff]);

    let day_dir = journal_root.join("chronicle").join(day);
    feed_stat(&mut hasher, "day", &day_dir);

    let mut active_streams = BTreeSet::<String>::new();
    let mut glow_ids = BTreeSet::<String>::new();
    let mut raw_facets = BTreeSet::<String>::new();
    let mut has_bluesky = false;

    if day_dir.is_dir() {
        for (name, path) in read_dir_sorted_hashed(&mut hasher, "day", &day_dir) {
            feed_stat(&mut hasher, &format!("d/{name}"), &path);
            if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir()) {
                continue;
            }
            if name == "health" {
                for (hname, hpath) in read_dir_sorted_hashed(&mut hasher, "health", &path) {
                    feed_stat(&mut hasher, &format!("h/{hname}"), &hpath);
                }
                continue;
            }
            // Direct segment or stream directory.
            if solstone_core_format::segment::segment_key(&name).is_some() {
                feed_segment_files(
                    &mut hasher,
                    journal_root,
                    &format!("s/{name}"),
                    &path,
                    &mut glow_ids,
                    &mut raw_facets,
                );
            } else {
                active_streams.insert(name.clone());
                if name.starts_with("import.bluesky.") {
                    has_bluesky = true;
                }
                for (seg_name, seg_path) in
                    read_dir_sorted_hashed(&mut hasher, &format!("stream/{name}"), &path)
                {
                    feed_stat(&mut hasher, &format!("s/{name}/{seg_name}"), &seg_path);
                    if fs::symlink_metadata(&seg_path).is_ok_and(|m| m.is_dir()) {
                        feed_segment_files(
                            &mut hasher,
                            journal_root,
                            &format!("s/{name}/{seg_name}"),
                            &seg_path,
                            &mut glow_ids,
                            &mut raw_facets,
                        );
                    }
                }
            }
        }
    }

    // Hash only the classifications derived from `streams/<stream>.json`, not
    // file stat timestamps or mutable last-seen/heartbeat fields that change
    // on every live upload to another day.
    for stream in &active_streams {
        if crate::browser::valid_browser_stream(stream) {
            hasher.update(b"str-cls:");
            hasher.update(stream.as_bytes());
            hasher.update([0]);
            let flags: u8 = u8::from(solstone_core_segment::is_photos_stream(
                journal_root,
                stream,
            )) | (u8::from(solstone_core_segment::is_screenshots_stream(
                journal_root,
                stream,
            )) << 1)
                | (u8::from(solstone_core_segment::is_email_stream(journal_root, stream)) << 2)
                | (u8::from(solstone_core_segment::is_folder_stream(
                    journal_root,
                    stream,
                )) << 3)
                | (u8::from(
                    crate::segment_media::holds_obsidian_notes(journal_root, stream)
                        .unwrap_or(false),
                ) << 4);
            hasher.update([flags, 0xff]);
        }
    }

    // Glow publish receipts (`config/glow/received/<id>`) gate `glow::load` visibility.
    for id in &glow_ids {
        let receipt_path = journal_root.join("config/glow/received").join(id);
        feed_stat(&mut hasher, &format!("glow/{id}"), &receipt_path);
        if let Ok(bytes) =
            solstone_core_journal_io::read_regular_file_capped(&receipt_path, 4 * 1024)
        {
            hasher.update(b"glow-body:");
            hasher.update(&bytes);
            hasher.update([0xff]);
        }
    }

    // Facet declarations for every raw `owner_facet` slug (resolved or currently missing).
    for slug in &raw_facets {
        if let Ok(decl_path) =
            solstone_core_journal_io::durability::facet_declaration_path(journal_root, slug)
        {
            feed_stat(&mut hasher, &format!("fac/{slug}"), &decl_path);
            if let Ok(bytes) =
                solstone_core_journal_io::read_regular_file_capped(&decl_path, 16 * 1024)
            {
                hasher.update(b"fac-body:");
                hasher.update(&bytes);
                hasher.update([0xff]);
            }
        }
    }

    // Bluesky store feeds `attach_social_summaries` when `import.bluesky.*` streams exist.
    if has_bluesky {
        let bsky_dir = journal_root.join("imports/bluesky-source");
        for name in ["state.sqlite3", "state.sqlite3-wal", "state.sqlite3-shm"] {
            feed_stat(&mut hasher, &format!("bsky/{name}"), &bsky_dir.join(name));
        }
    }

    let digest: [u8; 32] = hasher.finalize().into();
    let hex = digest[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    DayFingerprint {
        revision: format!("v1:{hex}"),
        digest,
    }
}

fn read_prefix_bytes(path: &Path, cap: usize) -> Option<Vec<u8>> {
    if !fs::symlink_metadata(path)
        .ok()
        .is_some_and(|m| m.file_type().is_file())
    {
        return None;
    }
    let file = fs::File::open(path).ok()?;
    let mut buf = Vec::with_capacity(cap.min(4096));
    file.take(cap as u64).read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn extract_json_string_field(bytes: &[u8], key: &str) -> Option<String> {
    if let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(bytes) {
        return map
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
    }
    // Truncated prefix fallback for large JSON objects (e.g. >16 KiB folder_activity.json
    // or glow.json), trimming any multi-byte UTF-8 sequence split at the cut boundary.
    let text = match std::str::from_utf8(bytes) {
        Ok(s) => s,
        Err(err) if err.error_len().is_none() => {
            std::str::from_utf8(&bytes[..err.valid_up_to()]).ok()?
        }
        Err(_) => return None,
    };
    let needle = format!("\"{key}\"");
    let pos = text.find(&needle)?;
    let rest = text[pos + needle.len()..].trim_start().strip_prefix(':')?;
    let val = serde_json::Deserializer::from_str(rest.trim_start())
        .into_iter::<String>()
        .next()?
        .ok()?;
    let trimmed = val.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn is_safe_receipt_id(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && !id.contains('/')
        && !id.contains('\\')
        && !id.contains('\0')
}

/// Which language a recording waits for and why: settings, a release and the packs on this computer
/// change that, and none of them touches the day.
fn feed_waited_for(hasher: &mut Sha256, journal_root: &Path, raw: &Path) {
    let audio = raw
        .extension()
        .and_then(|extension| extension.to_str())
        .and_then(solstone_core_processing_record::media_kind)
        == Some(solstone_core_processing_record::MediaKind::Audio);
    if (audio || solstone_core_segment::glow::is_input(raw))
        && let Some((tag, state)) =
            solstone_core_system::speech_routing::change_waited_for(journal_root, raw)
    {
        hasher.update(b"waits:");
        hasher.update(tag.as_bytes());
        hasher.update(b":");
        hasher.update(state.defer_reason().as_bytes());
        hasher.update([0xff]);
    }
}

fn feed_segment_files(
    hasher: &mut Sha256,
    journal_root: &Path,
    prefix: &str,
    seg_dir: &Path,
    glow_ids: &mut BTreeSet<String>,
    raw_facets: &mut BTreeSet<String>,
) {
    let entries = read_dir_sorted_hashed(hasher, prefix, seg_dir);
    for (fname, fpath) in entries {
        feed_stat(hasher, &format!("{prefix}/{fname}"), &fpath);
        feed_waited_for(hasher, journal_root, &fpath);
        if fname.eq_ignore_ascii_case(solstone_core_format::content::LIBRARY_PHOTO_RESULT)
            && let Ok(bytes) = solstone_core_journal_io::read_regular_file_capped(&fpath, 4 * 1024)
        {
            hasher.update(b"lpr:");
            hasher.update(&bytes);
            hasher.update([0xff]);
        }
        // A sync rewrites this between equal-length values ("mixed" <-> "timed"),
        // which stat alone misses when it lands inside one timestamp tick.
        if fname == "transaction_timing.json"
            && let Ok(bytes) = solstone_core_journal_io::read_regular_file_capped(&fpath, 1024)
        {
            hasher.update(b"txn-timing:");
            hasher.update(&bytes);
            hasher.update([0xff]);
        }
        if fname == "glow.json"
            && let Some(bytes) = read_prefix_bytes(&fpath, 16 * 1024)
            && let Some(id) = extract_json_string_field(&bytes, "id")
            && is_safe_receipt_id(&id)
        {
            glow_ids.insert(id);
        }
        if fname == "talents" && fs::symlink_metadata(&fpath).is_ok_and(|m| m.is_dir()) {
            let folder_act = fpath.join(solstone_core_format::folder::FOLDER_ACTIVITY_FILE);
            if folder_act.exists() {
                feed_stat(hasher, &format!("{prefix}/talents/fa"), &folder_act);
                if let Some(bytes) = read_prefix_bytes(&folder_act, 16 * 1024)
                    && let Some(slug) = extract_json_string_field(&bytes, "owner_facet")
                {
                    raw_facets.insert(slug);
                }
            }
        }
        if fname == "items" && fs::symlink_metadata(&fpath).is_ok_and(|m| m.is_dir()) {
            for (item_id, item_dir) in
                read_dir_sorted_hashed(hasher, &format!("{prefix}/items"), &fpath)
            {
                feed_stat(hasher, &format!("{prefix}/items/{item_id}"), &item_dir);
                if fs::symlink_metadata(&item_dir).is_ok_and(|m| m.is_dir()) {
                    for (cname, cpath) in read_dir_sorted_hashed(
                        hasher,
                        &format!("{prefix}/items/{item_id}"),
                        &item_dir,
                    ) {
                        feed_stat(hasher, &format!("{prefix}/items/{item_id}/{cname}"), &cpath);
                        feed_waited_for(hasher, journal_root, &cpath);
                        if cname == "state.json"
                            && let Ok(bytes) =
                                solstone_core_journal_io::read_regular_file_capped(&cpath, 4 * 1024)
                        {
                            hasher.update(b"item-st:");
                            hasher.update(&bytes);
                            hasher.update([0xff]);
                        }
                    }
                }
            }
        }
    }
}

/// Return a cached `DayOverview` if present, fresh against the live filesystem,
/// and holding no time-dependent `analyzing` modality.
pub(crate) fn get_cached_day(journal_root: &Path, day: &str) -> Option<Arc<DayOverview>> {
    let identity = journal_identity(journal_root)?;
    let candidate = {
        let cache = DAY_CACHE.lock().unwrap_or_else(|p| p.into_inner());
        cache
            .entries
            .iter()
            .find(|entry| entry.key.0 == identity && entry.key.1 == day)
            .cloned()
    }?;
    if candidate.overview.has_analyzing || !candidate.overview.unreadable.is_empty() {
        return None;
    }
    let live = compute_day_fingerprint(journal_root, day);
    if live != candidate.fingerprint {
        return None;
    }
    // Refresh LRU order.
    let mut cache = DAY_CACHE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(pos) = cache
        .entries
        .iter()
        .position(|entry| entry.key.0 == identity && entry.key.1 == day)
        && let Some(entry) = cache.entries.remove(pos)
    {
        cache.entries.push_back(entry);
    }
    Some(candidate.overview)
}

pub(crate) fn put_cached_day(
    journal_root: &Path,
    day: &str,
    fingerprint: DayFingerprint,
    overview: Arc<DayOverview>,
) {
    if overview.has_analyzing || !overview.unreadable.is_empty() {
        return;
    }
    let Some(identity) = journal_identity(journal_root) else {
        return;
    };
    let mut cache = DAY_CACHE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(pos) = cache
        .entries
        .iter()
        .position(|entry| entry.key.0 == identity && entry.key.1 == day)
    {
        cache.entries.remove(pos);
    }
    while cache.entries.len() >= MAX_DAY_CACHE_ENTRIES {
        cache.entries.pop_front();
    }
    cache.entries.push_back(CachedDay {
        key: (identity, day.to_owned()),
        fingerprint,
        overview,
    });
}

pub(crate) fn get_cached_thumb(key: &ThumbCacheKey) -> Option<Arc<Vec<u8>>> {
    let mut cache = THUMB_CACHE.lock().unwrap_or_else(|p| p.into_inner());
    let pos = cache.entries.iter().position(|entry| &entry.key == key)?;
    let entry = cache.entries.remove(pos)?;
    let bytes = Arc::clone(&entry.bytes);
    cache.entries.push_back(entry);
    Some(bytes)
}

pub(crate) fn put_cached_thumb(key: ThumbCacheKey, bytes: Arc<Vec<u8>>) {
    let size = bytes.len();
    if size > MAX_THUMB_CACHE_BYTES {
        return;
    }
    let mut cache = THUMB_CACHE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(pos) = cache.entries.iter().position(|entry| entry.key == key)
        && let Some(old) = cache.entries.remove(pos)
    {
        cache.total_bytes = cache.total_bytes.saturating_sub(old.bytes.len());
    }
    while cache.entries.len() >= MAX_THUMB_CACHE_ENTRIES
        || cache.total_bytes.saturating_add(size) > MAX_THUMB_CACHE_BYTES
    {
        let Some(evicted) = cache.entries.pop_front() else {
            break;
        };
        cache.total_bytes = cache.total_bytes.saturating_sub(evicted.bytes.len());
    }
    cache.total_bytes = cache.total_bytes.saturating_add(size);
    cache.entries.push_back(CachedThumb { key, bytes });
}

#[cfg(test)]
pub(crate) fn thumb_cache_stats(identity: ObjectIdentity) -> (usize, usize) {
    let cache = THUMB_CACHE.lock().unwrap_or_else(|p| p.into_inner());
    let mut count = 0usize;
    let mut bytes = 0usize;
    for entry in &cache.entries {
        if entry.key.identity == identity {
            count += 1;
            bytes += entry.bytes.len();
        }
    }
    (count, bytes)
}

#[cfg(test)]
pub(crate) fn day_cache_len(identity: ObjectIdentity) -> usize {
    let cache = DAY_CACHE.lock().unwrap_or_else(|p| p.into_inner());
    cache
        .entries
        .iter()
        .filter(|entry| entry.key.0 == identity)
        .count()
}

#[cfg(test)]
mod tests {
    use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
    use solstone_core_system::speech_routing::{
        bind_intent_at_admission, hash_raw_file, unit_for_segment_raw,
    };

    use super::*;

    /// The day is drawn again when either kind of recording stops waiting.
    #[test]
    fn a_waiting_recording_and_a_waiting_voice_note_both_mark_their_day() {
        let voice_note = solstone_core_segment::glow::ENABLED.then_some("glow-0.gwav");
        for name in ["mic_audio.flac"].into_iter().chain(voice_note) {
            let root = tempfile::tempdir().unwrap();
            let segment = root.path().join("chronicle/20260304/talk/090000_300");
            std::fs::create_dir_all(&segment).unwrap();
            let raw = segment.join(name);
            std::fs::write(&raw, "speech").unwrap();
            let mark = || {
                let mut hasher = Sha256::new();
                feed_waited_for(&mut hasher, root.path(), &raw);
                hasher.finalize()
            };
            let unmarked = mark();
            let digest = hash_raw_file(&raw).unwrap();
            bind_intent_at_admission(
                root.path(),
                &unit_for_segment_raw("20260304", "talk", "090000_300", name, false).unwrap(),
                name,
                &digest.sha256,
                digest.size,
                "ko",
                SpeechLanguageOrigin::JournalFollow,
            )
            .unwrap();
            let settings = root.path().join("config/journal.json");
            std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
            // Turned off here, then sent to a service that doesn't take it.
            let marks = [
                r#"{"transcribe": {"speech_packs": {"suppressed_languages": ["ko"]}}}"#,
                r#"{"services": {"confidential": {}}, "transcribe": {"confidential_audio": true, "backend": "confidential"}}"#,
            ]
            .map(|config| {
                std::fs::write(&settings, config).unwrap();
                mark()
            });
            assert_ne!(marks[0], unmarked, "{name}");
            assert_ne!(marks[1], unmarked, "{name}");
            assert_ne!(marks[0], marks[1], "{name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn empty_unreadable_segment_dir_changes_day_fingerprint() {
        use std::os::unix::fs::PermissionsExt;

        let root = tempfile::tempdir().unwrap();
        let empty_seg = root.path().join("chronicle/20260917/sample/170000_300");
        std::fs::create_dir_all(&empty_seg).unwrap();

        let hash_segment_files = || {
            let mut hasher = Sha256::new();
            let mut glow_ids = BTreeSet::new();
            let mut raw_facets = BTreeSet::new();
            feed_segment_files(
                &mut hasher,
                root.path(),
                "s/sample/170000_300",
                &empty_seg,
                &mut glow_ids,
                &mut raw_facets,
            );
            hasher.finalize()
        };

        let readable_hash = hash_segment_files();
        std::fs::set_permissions(&empty_seg, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::read_dir(&empty_seg).is_ok() {
            let _ = std::fs::set_permissions(&empty_seg, std::fs::Permissions::from_mode(0o755));
            return;
        }
        let unreadable_hash = hash_segment_files();
        std::fs::set_permissions(&empty_seg, std::fs::Permissions::from_mode(0o755)).unwrap();
        let restored_hash = hash_segment_files();

        assert_ne!(readable_hash, unreadable_hash);
        assert_eq!(readable_hash, restored_hash);

        for (tag, sub) in [
            ("stream/empty", "chronicle/20260917/empty"),
            ("health", "chronicle/20260917/health"),
        ] {
            let dir = root.path().join(sub);
            std::fs::create_dir_all(&dir).unwrap();
            let hash_dir = || {
                let mut hasher = Sha256::new();
                let _ = read_dir_sorted_hashed(&mut hasher, tag, &dir);
                hasher.finalize()
            };
            let before = hash_dir();
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).unwrap();
            let while_denied = hash_dir();
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
            let after = hash_dir();
            assert_ne!(
                before, while_denied,
                "{tag} read_dir error must perturb hash"
            );
            assert_eq!(before, after, "{tag} hash must restore");
        }
    }

    #[test]
    fn read_dir_sorted_hashed_perturbs_hash_on_enumeration_error() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("target");
        std::fs::create_dir(&target).unwrap();

        let hash_target = || {
            let mut hasher = Sha256::new();
            let entries = read_dir_sorted_hashed(&mut hasher, "stream/target", &target);
            (entries.len(), hasher.finalize())
        };

        let (before_len, before_hash) = hash_target();
        assert_eq!(before_len, 0);

        // Replace empty dir with a regular file so fs::read_dir reliably fails across all OSes.
        std::fs::remove_dir(&target).unwrap();
        std::fs::write(&target, b"").unwrap();
        assert!(std::fs::read_dir(&target).is_err());
        let (err_len, err_hash) = hash_target();
        assert_eq!(err_len, 0);
        assert_ne!(
            before_hash, err_hash,
            "enumeration error must not collide with empty readable directory"
        );

        std::fs::remove_file(&target).unwrap();
        std::fs::create_dir(&target).unwrap();
        let (after_len, after_hash) = hash_target();
        assert_eq!(after_len, 0);
        assert_eq!(before_hash, after_hash);
    }
}
