// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Stat-cached SHA-256 revision token and snapshot builder for pinned tiles,
//! exposed on `GET /api/system/status` (`tiles_pins_rev`) and `GET /app/tiles/api/pins`.
//!
//! Uses strictly no-follow `symlink_metadata` probing and returns `None`
//! (serialized as JSON `null`) whenever `tiles/registry.json` is corrupt,
//! unreadable, or a symlink — never impersonating an empty pin list and never
//! caching an error or stale revision across symlink substitution.

use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::TileError;
use crate::fs_util::{NoFollowFileStamp, StampProbe, probe_file_stamp_nofollow};
use crate::model::{TileIcon, TileOrigin, TileState, TilesRegistry};
use crate::store::RegistryStore;

/// Compact pin item served to native app `home` grids (`GET /app/tiles/api/pins`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinItem {
    pub tile_id: String,
    pub manifest_cid: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub icons: Vec<TileIcon>,
    pub origin: PinOriginSummary,
    pub pinned_at_ms: i64,
    pub has_pending_update: bool,
    pub has_wasm_asset: bool,
}

/// Compact origin attribution shown on a pinned home card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PinOriginSummary {
    Agent {
        label: String,
    },
    OwnerFile,
    AtprotoRecord {
        uri: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        handle_hint: Option<String>,
    },
}

impl From<&TileOrigin> for PinOriginSummary {
    /// The compact attribution a native app shows for a tile, pinned or not.
    fn from(origin: &TileOrigin) -> Self {
        match origin {
            TileOrigin::Agent { label, .. } => Self::Agent {
                label: label.clone(),
            },
            TileOrigin::OwnerFile { .. } | TileOrigin::Bundled { .. } => Self::OwnerFile,
            TileOrigin::AtprotoRecord {
                uri, handle_hint, ..
            } => Self::AtprotoRecord {
                uri: uri.clone(),
                handle_hint: handle_hint.clone(),
            },
        }
    }
}

/// Full response body for `GET /app/tiles/api/pins`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinsSnapshot {
    pub pins_rev: String,
    pub items: Vec<PinItem>,
}

/// Build the canonical sorted [`PinsSnapshot`] and its 64-hex SHA-256 revision
/// from an already-validated [`TilesRegistry`].
#[must_use]
pub fn snapshot_from_registry(registry: &TilesRegistry) -> PinsSnapshot {
    let mut items: Vec<PinItem> = registry
        .tiles
        .iter()
        .filter_map(|record| {
            let TileState::Installed {
                pinned: true,
                pinned_at_ms: Some(pinned_at_ms),
                ..
            } = record.state
            else {
                return None;
            };
            let origin = PinOriginSummary::from(&record.origin);
            Some(PinItem {
                tile_id: record.tile_id.clone(),
                manifest_cid: record.active.manifest_cid.clone(),
                name: record.active.name.clone(),
                short_name: record.active.short_name.clone(),
                theme_color: record.active.theme_color.clone(),
                background_color: record.active.background_color.clone(),
                icons: record.active.icons.clone(),
                origin,
                pinned_at_ms,
                has_pending_update: record.pending.is_some(),
                has_wasm_asset: record.active.has_wasm_asset,
            })
        })
        .collect();

    items.sort_by(|a, b| {
        a.pinned_at_ms
            .cmp(&b.pinned_at_ms)
            .then_with(|| a.tile_id.cmp(&b.tile_id))
    });

    let pins_rev = compute_pins_rev(&items);
    PinsSnapshot { pins_rev, items }
}

/// Deterministic 64-lowercase-hex SHA-256 over the canonical serialized pin items.
#[must_use]
pub fn compute_pins_rev(items: &[PinItem]) -> String {
    let bytes = serde_json::to_vec(items).expect("pin items serialize");
    let digest = Sha256::digest(&bytes);
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CachedKey {
    Absent,
    Regular(NoFollowFileStamp),
}

/// Process-local no-follow stat cache for `tiles_pins_rev`.
/// Mutating HTTP routes also call [`PinRevisionCache::invalidate`] synchronously
/// so same-tick same-length swaps never observe a stale revision.
#[derive(Debug, Default)]
pub struct PinRevisionCache {
    cached: Option<(CachedKey, String)>,
}

impl PinRevisionCache {
    #[must_use]
    pub fn new() -> Self {
        Self { cached: None }
    }

    /// Force the next [`Self::revision`] call to re-read `tiles/registry.json`.
    pub fn invalidate(&mut self) {
        self.cached = None;
    }

    /// Read the current `tiles_pins_rev`, returning `None` whenever
    /// `tiles/registry.json` is corrupt, unreadable, or a symlink. Never
    /// creates `tiles/`.
    pub fn revision(&mut self, journal_root: &Path) -> Option<String> {
        let key = match probe_file_stamp_nofollow(journal_root, "tiles", "registry.json") {
            StampProbe::Absent => CachedKey::Absent,
            StampProbe::Regular(stamp) => CachedKey::Regular(stamp),
            StampProbe::Invalid => {
                self.cached = None;
                return None;
            }
        };
        if let Some((ref prev_key, ref rev)) = self.cached
            && *prev_key == key
        {
            return Some(rev.clone());
        }
        let store = RegistryStore::new(journal_root);
        match store.read_registry_strict() {
            Ok(reg) => {
                let rev = snapshot_from_registry(&reg).pins_rev;
                self.cached = Some((key, rev.clone()));
                Some(rev)
            }
            Err(_) => {
                self.cached = None;
                None
            }
        }
    }

    /// Compute the full pins snapshot strictly (returning `Err(TileError)` on
    /// corrupt/symlink registry) and refresh the cached revision on success.
    pub fn snapshot(&mut self, journal_root: &Path) -> Result<PinsSnapshot, TileError> {
        let store = RegistryStore::new(journal_root);
        match store.read_registry_strict() {
            Ok(reg) => {
                let snap = snapshot_from_registry(&reg);
                match probe_file_stamp_nofollow(journal_root, "tiles", "registry.json") {
                    StampProbe::Absent => {
                        self.cached = Some((CachedKey::Absent, snap.pins_rev.clone()));
                    }
                    StampProbe::Regular(stamp) => {
                        self.cached = Some((CachedKey::Regular(stamp), snap.pins_rev.clone()));
                    }
                    StampProbe::Invalid => {
                        self.cached = None;
                    }
                }
                Ok(snap)
            }
            Err(err) => {
                self.cached = None;
                Err(err)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{InlineManifestInput, InlineResourceInput, build_inline_masl_package};
    use std::collections::BTreeMap;

    fn pkg(name: &str, html: &[u8]) -> crate::store::ValidatedPackage {
        build_inline_masl_package(
            InlineManifestInput {
                name: name.into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                headers: BTreeMap::new(),
                bytes: html.to_vec(),
            }],
            1024 * 1024,
        )
        .unwrap()
    }

    #[test]
    fn pins_revision_matches_empty_vector_updates_on_pin_and_returns_none_on_corrupt_or_symlink() {
        let tmp = tempfile::tempdir().unwrap();
        let mut cache = PinRevisionCache::new();
        let empty_rev = cache.revision(tmp.path()).expect("absent -> empty hash");
        assert_eq!(
            empty_rev,
            "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945"
        );
        assert!(!tmp.path().join("tiles").exists());

        let store = RegistryStore::new(tmp.path());
        let a = store
            .import_owner_package(
                pkg("A", b"<h1>a</h1>"),
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                true,
                10,
            )
            .unwrap()
            .record;
        let b = store
            .import_owner_package(
                pkg("B", b"<h1>b</h1>"),
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                11,
            )
            .unwrap()
            .record;
        cache.invalidate();
        let rev_a = cache.revision(tmp.path()).unwrap();
        assert_ne!(rev_a, empty_rev);

        // Same-tick same-length swap (unpin A, pin B) with invalidate().
        store.set_pinned(&a.tile_id, false, 12).unwrap();
        store.set_pinned(&b.tile_id, true, 12).unwrap();
        cache.invalidate();
        let rev_b = cache.revision(tmp.path()).unwrap();
        assert_ne!(rev_b, rev_a);

        // Corrupt registry returns None (never empty_rev or stale rev_b).
        let reg_path = tmp.path().join("tiles/registry.json");
        let saved = std::fs::read(&reg_path).unwrap();
        std::fs::write(&reg_path, b"corrupt").unwrap();
        assert_eq!(cache.revision(tmp.path()), None);

        // Restore valid file.
        std::fs::write(&reg_path, &saved).unwrap();
        assert_eq!(cache.revision(tmp.path()), Some(rev_b));

        // Replace valid cached registry with a symlink -> returns None (not stale cache!).
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = tmp.path().join("real-copy.json");
            std::fs::write(&outside, &saved).unwrap();
            std::fs::remove_file(&reg_path).unwrap();
            symlink(&outside, &reg_path).unwrap();
            assert_eq!(cache.revision(tmp.path()), None);
        }
    }
}
