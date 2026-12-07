// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Ephemeral chunked upload staging (`<journal_root>/tiles/staging/`) for MCP
//! agent tile suggestions larger than a single `200 KiB` HTTP/1 request frame.
//!
//! Durability & lock invariants:
//! - Excluded from backups and portable exports (`COPY_EXCLUDES`).
//! - Serialized under `tiles/staging/staging.lock`.
//! - When finalizing, `staging.lock` is ALWAYS acquired BEFORE `tiles/registry.json.lock`.
//! - Upload IDs are strictly server-minted CSPRNG tokens (`"tu_"` + 24 hex).
//! - Before appending a chunk at `offset == meta.bytes_staged`, the backing file's
//!   actual length MUST be `>= meta.bytes_staged` (never zero-extending a truncated
//!   file!); trailing uncommitted bytes from a prior crash are truncated off, new
//!   bytes are appended and `sync_data()`'d, and only then is `meta.json` atomically
//!   replaced.
//! - On finalize, each backing file MUST have `actual_len >= meta.bytes_staged`, and
//!   EXACTLY `meta.bytes_staged` bytes are read (ignoring any uncommitted tail).
//! - The 30-minute idle TTL is enforced on prune, append, AND finalize. Corrupt or
//!   missing `meta.json` subdirectories older than the TTL are pruned by directory
//!   `mtime` so a partial crash can never wedge the global upload slot cap.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{FileLock, hold_lock, write_json};

use crate::error::TileError;
use crate::fs_util::{
    BoundedFileRead, ensure_real_dir_chain_0700, join_safe_segment, open_rw_nofollow_0600,
    probe_real_dir_chain, read_regular_nofollow_bounded, refuse_existing_symlink,
    remove_dir_tree_nofollow,
};
use crate::manifest::{
    InlineResourceInput, validate_header_entry, validate_header_value, validate_resource_path,
};
use crate::model::{is_valid_upload_id, mint_upload_id};
use crate::store::RegistryStore;
use crate::{
    MAX_MCP_CHUNK_BYTES, MAX_MCP_OPEN_UPLOADS_GLOBAL, MAX_MCP_OPEN_UPLOADS_PER_AGENT,
    MAX_MCP_TOTAL_BYTES, MAX_RESOURCE_COUNT, MCP_STAGING_TTL_MS,
};

const STAGING_SCHEMA: u32 = 1;
const MAX_META_BYTES: usize = 512 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StagedUploadMeta {
    schema: u32,
    upload_id: String,
    authority_id: String,
    created_at_ms: i64,
    updated_at_ms: i64,
    total_bytes: u64,
    resources: BTreeMap<String, StagedResourceMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StagedResourceMeta {
    file_hash: String,
    content_type: String,
    headers: BTreeMap<String, String>,
    bytes_staged: u64,
}

/// Input to one `stage_tile_resource` call.
#[derive(Debug, Clone)]
pub struct StagedChunkInput<'a> {
    pub authority_id: &'a str,
    pub upload_id: Option<&'a str>,
    pub path: &'a str,
    pub content_type: Option<&'a str>,
    pub headers: Option<BTreeMap<String, String>>,
    pub offset: u64,
    pub chunk: &'a [u8],
    pub now_ms: i64,
}

/// Receipt returned after staging one chunk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StagedChunkReceipt {
    pub upload_id: String,
    pub path: String,
    pub bytes_staged: u64,
    pub total_bytes: u64,
    pub resource_count: usize,
}

/// Read-only materialized staged resources ready for inline MASL verification.
#[derive(Debug, Clone)]
pub struct StagedPackageData {
    pub resources: Vec<InlineResourceInput>,
}

/// Typed staging error with agent-actionable recovery variants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StagingError {
    Invalid(String),
    UploadNotFound,
    OffsetMismatch { expected_offset: u64 },
    StagingLimitReached { reason: String },
    TooLarge(String),
    TooManyResources,
    Corrupt(String),
    Tile(TileError),
}

impl From<TileError> for StagingError {
    fn from(value: TileError) -> Self {
        Self::Tile(value)
    }
}

/// Handle for ephemeral MCP chunk staging under `<journal_root>/tiles/staging/`.
#[derive(Debug, Clone)]
pub struct TileStagingStore {
    root: PathBuf,
}

impl TileStagingStore {
    #[must_use]
    pub fn new(journal_root: impl AsRef<Path>) -> Self {
        Self {
            root: journal_root.as_ref().to_path_buf(),
        }
    }

    fn acquire_staging_lock(&self) -> Result<(PathBuf, FileLock), StagingError> {
        let staging_dir = ensure_real_dir_chain_0700(&self.root, &["tiles", "staging"])
            .map_err(StagingError::Corrupt)?;
        let lock_target =
            join_safe_segment(&staging_dir, "staging").map_err(StagingError::Corrupt)?;
        let lock = hold_lock(&lock_target, RegistryStore::lock_options())
            .map_err(|e| StagingError::Corrupt(format!("could not lock staging dir: {e}")))?;
        Ok((staging_dir, lock))
    }

    /// Append one chunk (`<= 128 KiB` decoded) into a new or existing upload
    /// owned strictly by `input.authority_id`.
    pub fn stage_chunk(
        &self,
        input: StagedChunkInput<'_>,
    ) -> Result<StagedChunkReceipt, StagingError> {
        validate_resource_path(input.path)?;
        if input.chunk.len() > MAX_MCP_CHUNK_BYTES {
            return Err(StagingError::TooLarge(format!(
                "chunk size {} exceeds {MAX_MCP_CHUNK_BYTES} bytes",
                input.chunk.len()
            )));
        }
        if let Some(uid) = input.upload_id
            && !is_valid_upload_id(uid)
        {
            return Err(StagingError::Invalid(
                "upload_id must be a server-issued tu_<24-hex> token".to_owned(),
            ));
        }

        // Validate optional headers up front.
        let validated_headers = if let Some(raw_headers) = input.headers {
            let mut clean = BTreeMap::new();
            for (k, v) in raw_headers {
                if k == "content-type" || k == "src" {
                    return Err(StagingError::Invalid(format!(
                        "header '{k}' must not be placed inside headers"
                    )));
                }
                if validate_header_entry(&k, &v)? {
                    clean.insert(k, v);
                }
            }
            Some(clean)
        } else {
            None
        };
        if let Some(ct) = input.content_type {
            validate_header_value("content-type", ct)?;
        }

        let (staging_dir, _lock) = self.acquire_staging_lock()?;
        let (total_open, agent_open) =
            prune_and_count_uploads(&staging_dir, input.authority_id, input.now_ms);

        let (upload_id, upload_dir, mut meta, is_new) = match input.upload_id {
            None => {
                if agent_open >= MAX_MCP_OPEN_UPLOADS_PER_AGENT {
                    return Err(StagingError::StagingLimitReached {
                        reason: format!(
                            "at most {MAX_MCP_OPEN_UPLOADS_PER_AGENT} open uploads are allowed per agent"
                        ),
                    });
                }
                if total_open >= MAX_MCP_OPEN_UPLOADS_GLOBAL {
                    return Err(StagingError::StagingLimitReached {
                        reason: format!(
                            "journal staging limit ({MAX_MCP_OPEN_UPLOADS_GLOBAL} open uploads) reached"
                        ),
                    });
                }
                let uid = mint_unique_upload_id(&staging_dir)?;
                let udir = ensure_real_dir_chain_0700(&self.root, &["tiles", "staging", &uid])
                    .map_err(StagingError::Corrupt)?;
                let meta = StagedUploadMeta {
                    schema: STAGING_SCHEMA,
                    upload_id: uid.clone(),
                    authority_id: input.authority_id.to_owned(),
                    created_at_ms: input.now_ms,
                    updated_at_ms: input.now_ms,
                    total_bytes: 0,
                    resources: BTreeMap::new(),
                };
                (uid, udir, meta, true)
            }
            Some(uid) => {
                let udir = join_safe_segment(&staging_dir, uid)
                    .map_err(|_| StagingError::UploadNotFound)?;
                let meta = read_upload_meta(&udir)?.ok_or(StagingError::UploadNotFound)?;
                if meta.authority_id != input.authority_id {
                    return Err(StagingError::UploadNotFound);
                }
                if is_expired(meta.updated_at_ms, input.now_ms) {
                    let _ = remove_dir_tree_nofollow(&udir);
                    return Err(StagingError::UploadNotFound);
                }
                (uid.to_owned(), udir, meta, false)
            }
        };

        let files_dir =
            ensure_real_dir_chain_0700(&upload_dir, &["files"]).map_err(StagingError::Corrupt)?;
        let file_hash = hash_path(input.path);
        let file_path = join_safe_segment(&files_dir, &file_hash).map_err(StagingError::Corrupt)?;

        let existing = meta.resources.get(input.path).cloned();
        let (content_type, headers, committed_len) = match existing {
            None => {
                if input.offset != 0 {
                    if is_new {
                        let _ = remove_dir_tree_nofollow(&upload_dir);
                    }
                    return Err(StagingError::OffsetMismatch { expected_offset: 0 });
                }
                if meta.resources.len() >= MAX_RESOURCE_COUNT {
                    return Err(StagingError::TooManyResources);
                }
                let Some(ct) = input.content_type else {
                    if is_new {
                        let _ = remove_dir_tree_nofollow(&upload_dir);
                    }
                    return Err(StagingError::Invalid(
                        "content_type is required on the first chunk (offset 0)".to_owned(),
                    ));
                };
                (ct.to_owned(), validated_headers.unwrap_or_default(), 0u64)
            }
            Some(entry) => {
                if input.offset != entry.bytes_staged {
                    return Err(StagingError::OffsetMismatch {
                        expected_offset: entry.bytes_staged,
                    });
                }
                if let Some(ct) = input.content_type
                    && ct != entry.content_type
                {
                    return Err(StagingError::Invalid(
                        "content_type on continuation chunk does not match offset 0".to_owned(),
                    ));
                }
                if let Some(hdrs) = validated_headers
                    && hdrs != entry.headers
                {
                    return Err(StagingError::Invalid(
                        "headers on continuation chunk do not match offset 0".to_owned(),
                    ));
                }
                (entry.content_type, entry.headers, entry.bytes_staged)
            }
        };

        let chunk_len = input.chunk.len() as u64;
        let next_total = meta.total_bytes.saturating_add(chunk_len);
        if next_total > MAX_MCP_TOTAL_BYTES {
            if is_new {
                let _ = remove_dir_tree_nofollow(&upload_dir);
            }
            return Err(StagingError::TooLarge(format!(
                "staged upload total exceeds {MAX_MCP_TOTAL_BYTES} bytes"
            )));
        }

        // Open backing file without following symlinks. Verify actual_len >= committed_len
        // BEFORE truncating so we NEVER silently zero-extend a shortened file!
        let mut file = open_rw_nofollow_0600(&file_path)
            .map_err(|e| StagingError::Corrupt(format!("open staged file: {e}")))?;
        let actual_len = file
            .metadata()
            .map_err(|e| StagingError::Corrupt(format!("stat staged file: {e}")))?
            .len();
        if actual_len < committed_len {
            return Err(StagingError::Corrupt(format!(
                "staged resource '{}' is truncated ({actual_len} < {committed_len}); start a new upload",
                input.path
            )));
        }
        if actual_len > committed_len {
            file.set_len(committed_len)
                .map_err(|e| StagingError::Corrupt(format!("truncate uncommitted tail: {e}")))?;
        }
        file.seek(SeekFrom::Start(committed_len))
            .map_err(|e| StagingError::Corrupt(format!("seek staged file: {e}")))?;
        file.write_all(input.chunk)
            .map_err(|e| StagingError::Corrupt(format!("write staged chunk: {e}")))?;
        file.sync_data()
            .map_err(|e| StagingError::Corrupt(format!("sync staged chunk: {e}")))?;
        drop(file);

        let new_bytes_staged = committed_len.saturating_add(chunk_len);
        meta.total_bytes = next_total;
        meta.updated_at_ms = input.now_ms;
        meta.resources.insert(
            input.path.to_owned(),
            StagedResourceMeta {
                file_hash,
                content_type,
                headers,
                bytes_staged: new_bytes_staged,
            },
        );

        let meta_path =
            join_safe_segment(&upload_dir, "meta.json").map_err(StagingError::Corrupt)?;
        refuse_existing_symlink(&meta_path).map_err(StagingError::Corrupt)?;
        write_json(&meta_path, &meta, RegistryStore::json_options())
            .map_err(|e| StagingError::Corrupt(format!("commit staging meta.json: {e}")))?;

        Ok(StagedChunkReceipt {
            upload_id,
            path: input.path.to_owned(),
            bytes_staged: new_bytes_staged,
            total_bytes: meta.total_bytes,
            resource_count: meta.resources.len(),
        })
    }

    /// Execute `action` while holding `tiles/staging/staging.lock` so staged
    /// finalization acquires `staging.lock` BEFORE `tiles/registry.json.lock`,
    /// blocking concurrent chunk appends and duplicate concurrent finalizations.
    ///
    /// If `action` returns `Ok((value, true))`, the consumed `<upload_id>/`
    /// directory is deleted before releasing `staging.lock`.
    pub fn with_finalize_lock<T, E, F>(
        &self,
        upload_id: &str,
        authority_id: &str,
        now_ms: i64,
        action: F,
    ) -> Result<T, E>
    where
        F: FnOnce(
            &mut dyn FnMut() -> Result<StagedPackageData, StagingError>,
        ) -> Result<(T, bool), E>,
        E: From<StagingError>,
    {
        if !is_valid_upload_id(upload_id) {
            return Err(StagingError::Invalid(
                "upload_id must be a server-issued tu_<24-hex> token".to_owned(),
            )
            .into());
        }
        let (staging_dir, _lock) = self.acquire_staging_lock().map_err(E::from)?;
        let _ = prune_and_count_uploads(&staging_dir, authority_id, now_ms);

        let mut loader =
            || load_staged_upload_locked(&staging_dir, upload_id, authority_id, now_ms);
        let (result, consume) = action(&mut loader)?;
        if consume && let Ok(udir) = join_safe_segment(&staging_dir, upload_id) {
            let _ = remove_dir_tree_nofollow(&udir);
        }
        Ok(result)
    }

    /// Remove expired or orphaned staging directories (no-op if `tiles/staging` is absent).
    pub fn prune_expired(&self, now_ms: i64) -> Result<(), StagingError> {
        if !probe_real_dir_chain(&self.root, &["tiles", "staging"])
            .map_err(StagingError::Corrupt)?
        {
            return Ok(());
        }
        let (staging_dir, _lock) = self.acquire_staging_lock()?;
        let _ = prune_and_count_uploads(&staging_dir, "", now_ms);
        Ok(())
    }
}

fn load_staged_upload_locked(
    staging_dir: &Path,
    upload_id: &str,
    authority_id: &str,
    now_ms: i64,
) -> Result<StagedPackageData, StagingError> {
    let udir =
        join_safe_segment(staging_dir, upload_id).map_err(|_| StagingError::UploadNotFound)?;
    let meta = read_upload_meta(&udir)?.ok_or(StagingError::UploadNotFound)?;
    if meta.authority_id != authority_id {
        return Err(StagingError::UploadNotFound);
    }
    if is_expired(meta.updated_at_ms, now_ms) {
        let _ = remove_dir_tree_nofollow(&udir);
        return Err(StagingError::UploadNotFound);
    }
    if meta.total_bytes > MAX_MCP_TOTAL_BYTES {
        return Err(StagingError::TooLarge(format!(
            "staged upload exceeds {MAX_MCP_TOTAL_BYTES} bytes"
        )));
    }
    if meta.resources.len() > MAX_RESOURCE_COUNT {
        return Err(StagingError::TooManyResources);
    }
    if !probe_real_dir_chain(&udir, &["files"]).map_err(StagingError::Corrupt)? {
        return Err(StagingError::Corrupt(
            "staged files directory missing".to_owned(),
        ));
    }
    let files_dir = udir.join("files");
    let mut resources = Vec::with_capacity(meta.resources.len());
    let mut sum: u64 = 0;

    for (path, entry) in meta.resources {
        let fpath =
            join_safe_segment(&files_dir, &entry.file_hash).map_err(StagingError::Corrupt)?;
        let expected = usize::try_from(entry.bytes_staged)
            .map_err(|_| StagingError::TooLarge("resource length overflow".to_owned()))?;
        if expected as u64 > MAX_MCP_TOTAL_BYTES {
            return Err(StagingError::TooLarge(
                "staged resource exceeds limit".to_owned(),
            ));
        }
        sum = sum.saturating_add(entry.bytes_staged);
        if sum > MAX_MCP_TOTAL_BYTES {
            return Err(StagingError::TooLarge(
                "staged upload exceeds limit".to_owned(),
            ));
        }

        // Open no-follow, verify actual_len >= bytes_staged (never zero-extend),
        // and read EXACTLY bytes_staged bytes (ignoring any uncommitted tail!).
        let bytes = read_exact_prefix_nofollow(&fpath, expected)
            .map_err(|msg| StagingError::Corrupt(format!("staged resource '{path}': {msg}")))?;
        resources.push(InlineResourceInput {
            path,
            content_type: entry.content_type,
            headers: entry.headers,
            bytes,
        });
    }
    Ok(StagedPackageData { resources })
}

fn read_exact_prefix_nofollow(path: &Path, expected_len: usize) -> Result<Vec<u8>, String> {
    #[cfg(unix)]
    let file = {
        use nix::fcntl::{AT_FDCWD, OFlag, openat};
        use nix::sys::stat::Mode;
        let flags = OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK;
        let fd = openat(AT_FDCWD, path, flags, Mode::empty()).map_err(|e| e.to_string())?;
        fs::File::from(fd)
    };
    #[cfg(windows)]
    let file = {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        let file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(|e| e.to_string())?;
        let meta = file.metadata().map_err(|e| e.to_string())?;
        if meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
        {
            return Err("refusing symlink".to_owned());
        }
        file
    };

    let meta = file.metadata().map_err(|e| e.to_string())?;
    if !meta.file_type().is_file() {
        return Err("not a regular file".to_owned());
    }
    if meta.len() < expected_len as u64 {
        return Err(format!(
            "truncated ({} < {expected_len}); start a new upload",
            meta.len()
        ));
    }
    let mut buf = vec![0u8; expected_len];
    let mut limited = file.take(expected_len as u64);
    limited.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

fn read_upload_meta(upload_dir: &Path) -> Result<Option<StagedUploadMeta>, StagingError> {
    let meta = match fs::symlink_metadata(upload_dir) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(StagingError::Corrupt(e.to_string())),
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return Err(StagingError::Corrupt(
            "invalid staged upload directory".to_owned(),
        ));
    }
    let meta_path = join_safe_segment(upload_dir, "meta.json").map_err(StagingError::Corrupt)?;
    match read_regular_nofollow_bounded(&meta_path, MAX_META_BYTES) {
        BoundedFileRead::Absent => Ok(None),
        BoundedFileRead::Invalid(reason) => Err(StagingError::Corrupt(reason)),
        BoundedFileRead::Present(bytes) => {
            if bytes.trim_ascii().is_empty() {
                return Err(StagingError::Corrupt("empty staging meta.json".to_owned()));
            }
            let parsed: StagedUploadMeta = serde_json::from_slice(&bytes)
                .map_err(|e| StagingError::Corrupt(format!("bad staging meta.json: {e}")))?;
            if parsed.schema != STAGING_SCHEMA || !is_valid_upload_id(&parsed.upload_id) {
                return Err(StagingError::Corrupt("invalid staging metadata".to_owned()));
            }
            Ok(Some(parsed))
        }
    }
}

fn is_expired(updated_at_ms: i64, now_ms: i64) -> bool {
    now_ms.saturating_sub(updated_at_ms) > MCP_STAGING_TTL_MS
}

fn dir_mtime_ms(dir: &Path) -> Option<i64> {
    let modified = fs::symlink_metadata(dir).ok()?.modified().ok()?;
    let dur = modified.duration_since(UNIX_EPOCH).ok()?;
    i64::try_from(dur.as_millis()).ok()
}

/// Prune expired upload directories (including corrupt/missing `meta.json`
/// subdirs using directory `mtime`) and count remaining `(global, for_agent)`.
fn prune_and_count_uploads(staging_dir: &Path, authority_id: &str, now_ms: i64) -> (usize, usize) {
    let Ok(entries) = fs::read_dir(staging_dir) else {
        return (0, 0);
    };
    let mut total = 0usize;
    let mut agent = 0usize;
    for entry in entries.flatten() {
        let os_name = entry.file_name();
        let Some(name) = os_name.to_str() else {
            continue;
        };
        if name.ends_with(".lock") || !name.starts_with("tu_") {
            continue;
        }
        let Ok(ftype) = entry.file_type() else {
            continue;
        };
        if ftype.is_symlink() || !ftype.is_dir() {
            continue;
        }
        let udir = entry.path();
        match read_upload_meta(&udir) {
            Ok(Some(meta)) => {
                if is_expired(meta.updated_at_ms, now_ms) {
                    let _ = remove_dir_tree_nofollow(&udir);
                } else {
                    total += 1;
                    if !authority_id.is_empty() && meta.authority_id == authority_id {
                        agent += 1;
                    }
                }
            }
            Ok(None) | Err(_) => {
                // Corrupt or missing meta.json after crash: prune once older than TTL
                // using wall-clock dir mtime (against current system time OR now_ms).
                let fallback_now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .and_then(|d| i64::try_from(d.as_millis()).ok())
                    .unwrap_or(now_ms);
                let effective_now = now_ms.max(fallback_now);
                let expired = dir_mtime_ms(&udir).is_some_and(|m| is_expired(m, effective_now));
                if expired {
                    let _ = remove_dir_tree_nofollow(&udir);
                } else {
                    total += 1;
                }
            }
        }
    }
    (total, agent)
}

fn mint_unique_upload_id(staging_dir: &Path) -> Result<String, StagingError> {
    for _ in 0..16 {
        let uid = mint_upload_id().map_err(StagingError::Corrupt)?;
        if !staging_dir.join(&uid).exists() {
            return Ok(uid);
        }
    }
    Err(StagingError::Corrupt(
        "could not allocate unique upload_id".to_owned(),
    ))
}

fn hash_path(path: &str) -> String {
    let digest = Sha256::digest(path.as_bytes());
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staging_truncates_uncommitted_tail_rejects_shortened_file_and_enforces_ttl() {
        let tmp = tempfile::tempdir().unwrap();
        let staging = TileStagingStore::new(tmp.path());
        let t0 = 1_700_000_000_000i64;

        let r1 = staging
            .stage_chunk(StagedChunkInput {
                authority_id: "oauth:alice",
                upload_id: None,
                path: "/",
                content_type: Some("text/html"),
                headers: None,
                offset: 0,
                chunk: b"<h1>hello ",
                now_ms: t0,
            })
            .unwrap();
        assert!(is_valid_upload_id(&r1.upload_id));

        // Cross-agent append & arbitrary upload_id fail closed.
        assert_eq!(
            staging.stage_chunk(StagedChunkInput {
                authority_id: "oauth:bob",
                upload_id: Some(&r1.upload_id),
                path: "/",
                content_type: None,
                headers: None,
                offset: 10,
                chunk: b"x",
                now_ms: t0 + 1,
            }),
            Err(StagingError::UploadNotFound)
        );
        assert!(matches!(
            staging.stage_chunk(StagedChunkInput {
                authority_id: "oauth:alice",
                upload_id: Some("../escape"),
                path: "/",
                content_type: None,
                headers: None,
                offset: 0,
                chunk: b"x",
                now_ms: t0 + 1,
            }),
            Err(StagingError::Invalid(_))
        ));

        // Out-of-order offset echoes expected_offset.
        assert_eq!(
            staging.stage_chunk(StagedChunkInput {
                authority_id: "oauth:alice",
                upload_id: Some(&r1.upload_id),
                path: "/",
                content_type: None,
                headers: None,
                offset: 99,
                chunk: b"world</h1>",
                now_ms: t0 + 2,
            }),
            Err(StagingError::OffsetMismatch {
                expected_offset: 10
            })
        );

        // Simulate post-append crash leaving trailing uncommitted bytes past meta.bytes_staged.
        let backing = tmp
            .path()
            .join("tiles/staging")
            .join(&r1.upload_id)
            .join("files")
            .join(hash_path("/"));
        let mut raw = fs::read(&backing).unwrap();
        raw.extend_from_slice(b"CRASH_GARBAGE");
        fs::write(&backing, &raw).unwrap();

        // Direct finalize without another append reads ONLY committed prefix (10 bytes)!
        let prefix_bytes: Vec<u8> = staging
            .with_finalize_lock::<_, StagingError, _>(
                &r1.upload_id,
                "oauth:alice",
                t0 + 5,
                |load| {
                    let data = load()?;
                    Ok((data.resources[0].bytes.clone(), false))
                },
            )
            .unwrap();
        assert_eq!(prefix_bytes, b"<h1>hello ");

        // Next append at offset 10 truncates trailing garbage before appending.
        let r2 = staging
            .stage_chunk(StagedChunkInput {
                authority_id: "oauth:alice",
                upload_id: Some(&r1.upload_id),
                path: "/",
                content_type: None,
                headers: None,
                offset: 10,
                chunk: b"world</h1>",
                now_ms: t0 + 10,
            })
            .unwrap();
        assert_eq!(r2.bytes_staged, 20);
        assert_eq!(fs::read(&backing).unwrap(), b"<h1>hello world</h1>");

        // Shortening backing file below meta.bytes_staged MUST fail closed (no zero-extension!).
        fs::write(&backing, b"<h1>short").unwrap();
        assert!(matches!(
            staging.stage_chunk(StagedChunkInput {
                authority_id: "oauth:alice",
                upload_id: Some(&r1.upload_id),
                path: "/",
                content_type: None,
                headers: None,
                offset: 20,
                chunk: b"!",
                now_ms: t0 + 15,
            }),
            Err(StagingError::Corrupt(_))
        ));
        assert!(matches!(
            staging.with_finalize_lock::<_, StagingError, _>(
                &r1.upload_id,
                "oauth:alice",
                t0 + 15,
                |load| {
                    let _ = load()?;
                    Ok(((), true))
                }
            ),
            Err(StagingError::Corrupt(_))
        ));

        // Restore length and verify idle TTL expires append & finalize without a new upload.
        fs::write(&backing, b"<h1>hello world</h1>").unwrap();
        assert_eq!(
            staging.stage_chunk(StagedChunkInput {
                authority_id: "oauth:alice",
                upload_id: Some(&r1.upload_id),
                path: "/",
                content_type: None,
                headers: None,
                offset: 20,
                chunk: b"!",
                now_ms: t0 + 10 + MCP_STAGING_TTL_MS + 1,
            }),
            Err(StagingError::UploadNotFound)
        );
    }

    #[test]
    fn corrupt_meta_subdir_pruned_past_ttl_without_blocking_other_agents() {
        let tmp = tempfile::tempdir().unwrap();
        let staging = TileStagingStore::new(tmp.path());
        let stale_dir = tmp.path().join("tiles/staging/tu_000000000000000000000001");
        fs::create_dir_all(&stale_dir).unwrap();
        fs::write(stale_dir.join("meta.json"), b"").unwrap();

        let far_future = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
            + MCP_STAGING_TTL_MS
            + 60_000;
        let r = staging
            .stage_chunk(StagedChunkInput {
                authority_id: "oauth:alice",
                upload_id: None,
                path: "/",
                content_type: Some("text/html"),
                headers: None,
                offset: 0,
                chunk: b"ok",
                now_ms: far_future,
            })
            .unwrap();
        assert!(is_valid_upload_id(&r.upload_id));
        assert!(!stale_dir.exists());
    }
}
