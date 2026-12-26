// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Isolated, quota-limited per-tile key-value store (`tiles/stores/<tile_id>.json`).
//!
//! All writes acquire `tiles/registry.json.lock` via [`RegistryStore`] and verify
//! that `tile_id` is still `Installed` (and matches `expected_manifest_cid` when
//! session-scoped) before writing, so a delayed write can never resurrect a
//! removed tile's store. There are no per-tile `.lock` files.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::write_json;

use crate::error::{TileError, TileReasonCode};
use crate::fs_util::{
    BoundedFileRead, ensure_real_dir_chain_0700, join_safe_segment, probe_real_dir_chain,
    read_regular_nofollow_bounded, refuse_existing_symlink,
};
use crate::model::is_valid_tile_id;
use crate::store::RegistryStore;
use crate::{MAX_STORE_KEY_BYTES, MAX_STORE_KEYS, MAX_STORE_TOTAL_BYTES, MAX_STORE_VALUE_BYTES};

const STORE_SCHEMA_VERSION: u32 = 1;
/// JSON writes a control character, one byte in a value, as `\u0001`.
const MAX_JSON_BYTES_PER_BYTE: usize = 6;
/// More than an entry's indent, quotes, colon, comma and newline take, or the
/// lines around all of them.
const MAX_JSON_FRAME_BYTES: usize = 64;
/// The largest file a store within its quotas can be written as.
const MAX_STORE_FILE_BYTES: usize =
    MAX_STORE_TOTAL_BYTES * MAX_JSON_BYTES_PER_BYTE + (MAX_STORE_KEYS + 1) * MAX_JSON_FRAME_BYTES;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoreFile {
    schema: u32,
    entries: BTreeMap<String, String>,
}

impl Default for StoreFile {
    fn default() -> Self {
        Self {
            schema: STORE_SCHEMA_VERSION,
            entries: BTreeMap::new(),
        }
    }
}

/// Usage summary returned by store operations and tile detail endpoints.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KvStats {
    pub used_keys: usize,
    pub used_bytes: usize,
}

/// Specific KV refusal so `tp-data` envelope and HTTP relay can distinguish
/// `invalid` vs `quota` vs `session_not_found` vs `registry_corrupt` / `store_unavailable`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KvError {
    Invalid(String),
    Quota(String),
    SessionStale,
    TileNotFound,
    RegistryCorrupt(String),
    StoreCorrupt(String),
}

impl KvError {
    #[must_use]
    pub fn into_tile_error(self) -> TileError {
        match self {
            Self::Invalid(msg) => TileError::new(TileReasonCode::InvalidState, msg),
            Self::Quota(msg) => TileError::new(TileReasonCode::PayloadTooLarge, msg),
            Self::SessionStale => TileError::new(
                TileReasonCode::SessionNotFound,
                "tile was removed or updated",
            ),
            Self::TileNotFound => TileError::new(TileReasonCode::TileNotFound, "tile not found"),
            Self::RegistryCorrupt(msg) => TileError::new(TileReasonCode::RegistryCorrupt, msg),
            Self::StoreCorrupt(msg) => TileError::new(TileReasonCode::StoreUnavailable, msg),
        }
    }
}

/// Validate one per-tile KV key (`1..=128` UTF-8 bytes, no ASCII control bytes
/// `0x00..=0x1F` or `0x7F`, preventing newline injection across native hosts).
pub fn validate_store_key(key: &str) -> Result<(), KvError> {
    if key.is_empty() || key.len() > MAX_STORE_KEY_BYTES {
        return Err(KvError::Invalid(format!(
            "store key must be 1..={MAX_STORE_KEY_BYTES} UTF-8 bytes"
        )));
    }
    if key.bytes().any(|b| b <= 0x1f || b == 0x7f) {
        return Err(KvError::Invalid(
            "store key must not contain control characters or newlines".to_owned(),
        ));
    }
    Ok(())
}

/// Validate one per-tile KV value (`0..=4,096` UTF-8 bytes).
pub fn validate_store_value(value: &str) -> Result<(), KvError> {
    if value.len() > MAX_STORE_VALUE_BYTES {
        return Err(KvError::Quota(format!(
            "store value exceeds {MAX_STORE_VALUE_BYTES} UTF-8 bytes"
        )));
    }
    Ok(())
}

fn compute_stats(entries: &BTreeMap<String, String>) -> KvStats {
    let used_bytes = entries
        .iter()
        .map(|(k, v)| k.len().saturating_add(v.len()))
        .fold(0usize, usize::saturating_add);
    KvStats {
        used_keys: entries.len(),
        used_bytes,
    }
}

fn validate_store_file(file: &StoreFile) -> Result<KvStats, String> {
    if file.schema != STORE_SCHEMA_VERSION {
        return Err(format!("unsupported store schema {}", file.schema));
    }
    if file.entries.len() > MAX_STORE_KEYS {
        return Err("store entry count exceeds quota".to_owned());
    }
    for (k, v) in &file.entries {
        validate_store_key(k).map_err(|_| "invalid key in store file".to_owned())?;
        validate_store_value(v).map_err(|_| "invalid value in store file".to_owned())?;
    }
    let stats = compute_stats(&file.entries);
    if stats.used_bytes > MAX_STORE_TOTAL_BYTES {
        return Err("store byte total exceeds quota".to_owned());
    }
    Ok(stats)
}

/// Access handle for isolated per-tile KV stores under `<journal_root>/tiles/stores/`.
#[derive(Debug, Clone)]
pub struct TileKvStore {
    registry: RegistryStore,
}

impl TileKvStore {
    #[must_use]
    pub fn new(journal_root: impl AsRef<Path>) -> Self {
        Self {
            registry: RegistryStore::new(journal_root),
        }
    }

    fn read_strict_unlocked(&self, tile_id: &str) -> Result<StoreFile, KvError> {
        if !is_valid_tile_id(tile_id) {
            return Err(KvError::TileNotFound);
        }
        let exists = probe_real_dir_chain(self.registry.root(), &["tiles", "stores"])
            .map_err(KvError::StoreCorrupt)?;
        if !exists {
            return Ok(StoreFile::default());
        }
        let path = join_safe_segment(
            &self.registry.root().join("tiles").join("stores"),
            &format!("{tile_id}.json"),
        )
        .map_err(KvError::StoreCorrupt)?;
        match read_regular_nofollow_bounded(&path, MAX_STORE_FILE_BYTES) {
            BoundedFileRead::Absent => Ok(StoreFile::default()),
            BoundedFileRead::Invalid(reason) => Err(KvError::StoreCorrupt(reason)),
            BoundedFileRead::Present(bytes) => {
                if bytes.trim_ascii().is_empty() {
                    return Err(KvError::StoreCorrupt("store file is empty".to_owned()));
                }
                let parsed: StoreFile = serde_json::from_slice(&bytes)
                    .map_err(|e| KvError::StoreCorrupt(format!("store JSON parse error: {e}")))?;
                validate_store_file(&parsed).map_err(KvError::StoreCorrupt)?;
                Ok(parsed)
            }
        }
    }

    /// Return current usage stats for `tile_id` without creating directories.
    pub fn stats(&self, tile_id: &str) -> Result<KvStats, KvError> {
        let file = self.read_strict_unlocked(tile_id)?;
        Ok(compute_stats(&file.entries))
    }

    /// Read one key from `tile_id`'s store, verifying live installation and
    /// optional `expected_manifest_cid`.
    pub fn get(
        &self,
        tile_id: &str,
        expected_manifest_cid: Option<&str>,
        key: &str,
    ) -> Result<Option<String>, KvError> {
        validate_store_key(key)?;
        self.verify_tile_live(tile_id, expected_manifest_cid)?;
        let file = self.read_strict_unlocked(tile_id)?;
        Ok(file.entries.get(key).cloned())
    }

    /// List sorted keys (optionally filtered by `prefix`) from `tile_id`'s store.
    pub fn list(
        &self,
        tile_id: &str,
        expected_manifest_cid: Option<&str>,
        prefix: Option<&str>,
    ) -> Result<(Vec<String>, KvStats), KvError> {
        if let Some(p) = prefix
            && (p.len() > MAX_STORE_KEY_BYTES || p.bytes().any(|b| b <= 0x1f || b == 0x7f))
        {
            return Err(KvError::Invalid("invalid store prefix".to_owned()));
        }
        self.verify_tile_live(tile_id, expected_manifest_cid)?;
        let file = self.read_strict_unlocked(tile_id)?;
        let stats = compute_stats(&file.entries);
        let keys = file
            .entries
            .keys()
            .filter(|k| prefix.is_none_or(|p| k.starts_with(p)))
            .cloned()
            .collect();
        Ok((keys, stats))
    }

    /// Set `key = value` atomically under `tiles/registry.json.lock`. Overwriting
    /// an existing key subtracts its old byte count before checking quotas.
    pub fn put(
        &self,
        tile_id: &str,
        expected_manifest_cid: Option<&str>,
        key: &str,
        value: &str,
    ) -> Result<KvStats, KvError> {
        validate_store_key(key)?;
        validate_store_value(value)?;
        if !is_valid_tile_id(tile_id) {
            return Err(KvError::TileNotFound);
        }

        let _lock = self.registry.acquire_lock().map_err(map_lock_err)?;
        self.verify_tile_live(tile_id, expected_manifest_cid)?;
        let mut file = self.read_strict_unlocked(tile_id)?;
        let cur = compute_stats(&file.entries);

        let new_entry_bytes = key.len().saturating_add(value.len());
        let (next_keys, next_bytes) = if let Some(prev) = file.entries.get(key) {
            let old_entry_bytes = key.len().saturating_add(prev.len());
            (
                cur.used_keys,
                cur.used_bytes
                    .saturating_sub(old_entry_bytes)
                    .saturating_add(new_entry_bytes),
            )
        } else {
            (
                cur.used_keys.saturating_add(1),
                cur.used_bytes.saturating_add(new_entry_bytes),
            )
        };
        if next_keys > MAX_STORE_KEYS {
            return Err(KvError::Quota(format!(
                "store key limit ({MAX_STORE_KEYS}) exceeded"
            )));
        }
        if next_bytes > MAX_STORE_TOTAL_BYTES {
            return Err(KvError::Quota(format!(
                "store total byte limit ({MAX_STORE_TOTAL_BYTES}) exceeded"
            )));
        }

        file.entries.insert(key.to_owned(), value.to_owned());
        self.write_store_locked(tile_id, &file)?;
        Ok(KvStats {
            used_keys: next_keys,
            used_bytes: next_bytes,
        })
    }

    /// Delete `key` atomically under `tiles/registry.json.lock`.
    pub fn delete(
        &self,
        tile_id: &str,
        expected_manifest_cid: Option<&str>,
        key: &str,
    ) -> Result<(bool, KvStats), KvError> {
        validate_store_key(key)?;
        if !is_valid_tile_id(tile_id) {
            return Err(KvError::TileNotFound);
        }

        let _lock = self.registry.acquire_lock().map_err(map_lock_err)?;
        self.verify_tile_live(tile_id, expected_manifest_cid)?;
        let mut file = self.read_strict_unlocked(tile_id)?;
        let existed = file.entries.remove(key).is_some();
        let stats = compute_stats(&file.entries);
        if existed {
            self.write_store_locked(tile_id, &file)?;
        }
        Ok((existed, stats))
    }

    fn verify_tile_live(
        &self,
        tile_id: &str,
        expected_manifest_cid: Option<&str>,
    ) -> Result<(), KvError> {
        if !is_valid_tile_id(tile_id) {
            return Err(KvError::TileNotFound);
        }
        let reg = self
            .registry
            .read_registry_strict()
            .map_err(|e| match e.code {
                TileReasonCode::RegistryCorrupt => KvError::RegistryCorrupt(e.detail),
                _ => KvError::StoreCorrupt(e.detail),
            })?;
        let Some(tile) = reg.tiles.iter().find(|t| t.tile_id == tile_id) else {
            return Err(if expected_manifest_cid.is_some() {
                KvError::SessionStale
            } else {
                KvError::TileNotFound
            });
        };
        if !tile.is_installed() {
            return Err(KvError::SessionStale);
        }
        if let Some(expected) = expected_manifest_cid
            && tile.active.manifest_cid != expected
        {
            return Err(KvError::SessionStale);
        }
        Ok(())
    }

    fn write_store_locked(&self, tile_id: &str, file: &StoreFile) -> Result<(), KvError> {
        let stores_dir = ensure_real_dir_chain_0700(self.registry.root(), &["tiles", "stores"])
            .map_err(KvError::StoreCorrupt)?;
        let path = join_safe_segment(&stores_dir, &format!("{tile_id}.json"))
            .map_err(KvError::StoreCorrupt)?;
        refuse_existing_symlink(&path).map_err(KvError::StoreCorrupt)?;
        write_json(&path, file, RegistryStore::json_options())
            .map_err(|e| KvError::StoreCorrupt(format!("failed writing tile store: {e}")))
    }
}

fn map_lock_err(err: TileError) -> KvError {
    match err.code {
        TileReasonCode::RegistryCorrupt => KvError::RegistryCorrupt(err.detail),
        _ => KvError::StoreCorrupt(err.detail),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{InlineManifestInput, InlineResourceInput, build_inline_masl_package};
    use crate::model::TileOrigin;

    fn install_tile(store: &RegistryStore, name: &str, body: &[u8]) -> (String, String) {
        let pkg = build_inline_masl_package(
            InlineManifestInput {
                name: name.into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                headers: BTreeMap::new(),
                bytes: body.to_vec(),
            }],
            1024 * 1024,
        )
        .unwrap();
        let rec = store
            .import_owner_package(
                pkg,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                1,
            )
            .unwrap()
            .record;
        (rec.tile_id, rec.active.manifest_cid)
    }

    #[test]
    fn a_store_within_its_quotas_is_read_back_however_long_its_json_is() {
        let tmp = tempfile::tempdir().unwrap();
        let (tile, _) = install_tile(&RegistryStore::new(tmp.path()), "A", b"<h1>a</h1>");
        let kv = TileKvStore::new(tmp.path());
        kv.put(&tile, None, "theme", "dark").unwrap();
        let control = "\u{1}".repeat(MAX_STORE_VALUE_BYTES);
        for n in 0..11 {
            kv.put(&tile, None, &format!("k{n}"), &control).unwrap();
        }

        let kv = TileKvStore::new(tmp.path());
        let value = |key: &str| kv.get(&tile, None, key).unwrap();
        assert_eq!(value("theme").as_deref(), Some("dark"));
        for n in 0..11 {
            assert_eq!(value(&format!("k{n}")).as_deref(), Some(control.as_str()));
        }

        // Every key and every byte the quotas allow, with the shortest keys, so as
        // much as can be is written at its longest.
        let each = MAX_STORE_TOTAL_BYTES / MAX_STORE_KEYS - 1;
        let mut file = StoreFile::default();
        for key in ('0'..).take(MAX_STORE_KEYS) {
            file.entries.insert(key.to_string(), "\u{1}".repeat(each));
        }
        let full = validate_store_file(&file).unwrap();
        assert_eq!(full.used_bytes, MAX_STORE_TOTAL_BYTES);
        for key in ["theme".to_owned()]
            .into_iter()
            .chain((0..11).map(|n| format!("k{n}")))
        {
            kv.delete(&tile, None, &key).unwrap();
        }
        for (key, value) in &file.entries {
            kv.put(&tile, None, key, value).unwrap();
        }
        assert_eq!(TileKvStore::new(tmp.path()).stats(&tile).unwrap(), full);

        // The bound still holds for a file no store can grow to.
        let path = tmp.path().join(format!("tiles/stores/{tile}.json"));
        let mut bytes = std::fs::read(&path).unwrap();
        assert!(bytes.len() <= MAX_STORE_FILE_BYTES);
        bytes.resize(MAX_STORE_FILE_BYTES + 1, b' ');
        std::fs::write(&path, bytes).unwrap();
        assert!(matches!(kv.stats(&tile), Err(KvError::StoreCorrupt(_))));
    }

    #[test]
    fn kv_isolation_quotas_overwrite_at_cap_and_no_resurrection_after_remove() {
        let tmp = tempfile::tempdir().unwrap();
        let reg = RegistryStore::new(tmp.path());
        let kv = TileKvStore::new(tmp.path());
        let (a, a_cid) = install_tile(&reg, "A", b"<h1>a</h1>");
        let (b, b_cid) = install_tile(&reg, "B", b"<h1>b</h1>");

        // Control chars / newline and oversized key rejected.
        assert!(matches!(
            kv.put(&a, Some(&a_cid), "bad\nkey", "1"),
            Err(KvError::Invalid(_))
        ));
        assert!(matches!(
            kv.put(&a, Some(&a_cid), "", "1"),
            Err(KvError::Invalid(_))
        ));
        assert!(matches!(
            kv.put(&a, Some(&a_cid), &"k".repeat(MAX_STORE_KEY_BYTES + 1), "1"),
            Err(KvError::Invalid(_))
        ));
        assert!(matches!(
            kv.put(
                &a,
                Some(&a_cid),
                "k",
                &"v".repeat(MAX_STORE_VALUE_BYTES + 1)
            ),
            Err(KvError::Quota(_))
        ));

        // Keys with '/' allowed and isolated per tile.
        kv.put(&a, Some(&a_cid), "prefs/theme", "dark").unwrap();
        assert_eq!(kv.get(&b, Some(&b_cid), "prefs/theme").unwrap(), None);

        // Fill tile B to exactly 64 keys.
        for i in 0..MAX_STORE_KEYS {
            kv.put(&b, Some(&b_cid), &format!("k{i:02}"), "v").unwrap();
        }
        // 65th key fails with Quota.
        assert!(matches!(
            kv.put(&b, Some(&b_cid), "k_extra", "v"),
            Err(KvError::Quota(_))
        ));
        // Overwriting an existing key at 64 keys succeeds!
        let stats = kv.put(&b, Some(&b_cid), "k00", "updated").unwrap();
        assert_eq!(stats.used_keys, MAX_STORE_KEYS);

        // Removing tile A deletes its store and prevents subsequent resurrection.
        let a_store = tmp.path().join(format!("tiles/stores/{a}.json"));
        assert!(a_store.exists());
        reg.remove_tile(&a).unwrap();
        assert!(!a_store.exists());
        assert_eq!(
            kv.put(&a, Some(&a_cid), "after", "nope"),
            Err(KvError::SessionStale)
        );
        assert_eq!(
            kv.put(&a, None, "after", "nope"),
            Err(KvError::TileNotFound)
        );
        assert!(!a_store.exists());
    }

    #[test]
    fn kv_overwrite_at_exact_64kib_succeeds_and_corrupt_store_fails_closed() {
        let tmp = tempfile::tempdir().unwrap();
        let reg = RegistryStore::new(tmp.path());
        let kv = TileKvStore::new(tmp.path());
        let (a, a_cid) = install_tile(&reg, "Cap", b"<h1>cap</h1>");
        // Fill 16 entries of (4-byte key + 4092-byte value) = 65,536 bytes exact.
        let val = "x".repeat(4092);
        for i in 0..16 {
            kv.put(&a, Some(&a_cid), &format!("k{i:03}"), &val).unwrap();
        }
        let s = kv.stats(&a).unwrap();
        assert_eq!(s.used_bytes, MAX_STORE_TOTAL_BYTES);
        // Overwriting k000 with same-length value succeeds; 1 byte longer fails Quota.
        let val2 = "y".repeat(4092);
        assert_eq!(
            kv.put(&a, Some(&a_cid), "k000", &val2).unwrap().used_bytes,
            MAX_STORE_TOTAL_BYTES
        );
        let val_big = "y".repeat(4093);
        assert!(matches!(
            kv.put(&a, Some(&a_cid), "k000", &val_big),
            Err(KvError::Quota(_))
        ));

        // Corrupt 0-byte store fails closed without wiping.
        let path = tmp.path().join(format!("tiles/stores/{a}.json"));
        std::fs::write(&path, b"").unwrap();
        assert!(matches!(
            kv.get(&a, Some(&a_cid), "k000"),
            Err(KvError::StoreCorrupt(_))
        ));
        assert!(matches!(
            kv.put(&a, Some(&a_cid), "k000", "z"),
            Err(KvError::StoreCorrupt(_))
        ));
    }
}
