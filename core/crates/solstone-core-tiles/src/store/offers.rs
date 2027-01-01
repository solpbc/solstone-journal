// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Optional tiles are catalog entries, never drafts or installed records.
//! Only an explicit dismissal survives removal. Installation uses the same
//! registry commit as an upload, including the owner's pin choice.

use std::sync::LazyLock;

use super::*;
use crate::atproto::{FetchedAtprotoTile, fetch_public_tile};
use crate::manifest::validate_car_package;

const GAME_URI: &str = "at://did:plc:izttpdp3l6vss5crelt5kcux/ing.dasl.masl/3mcjwwoqjqs2v";
const GAME_RECORD: &str = "bafyreifgp34h3kkv5mohjovxkhj5di2pii3ldmqc6xdw7spsa2wbstybwi";
const GAME_MANIFEST: &str = "bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4";

#[derive(serde::Serialize)]
pub struct Offer {
    id: &'static str,
    name: String,
    description: Option<String>,
    theme_color: Option<String>,
    manifest_cid: String,
    uri: Option<&'static str>,
    #[serde(skip)]
    package: Option<ValidatedPackage>,
}

static CATALOG: LazyLock<Result<Vec<Offer>, TileError>> = LazyLock::new(|| {
    let mut list = Vec::new();
    for (id, bytes) in [
        (
            "gib",
            include_bytes!("../../../../../contracts/tiles/reference/gib.tile").as_slice(),
        ),
        (
            "people",
            include_bytes!("../../../../../contracts/tiles/reference/people.tile"),
        ),
        (
            "body",
            include_bytes!("../../../../../contracts/tiles/reference/body.tile"),
        ),
        (
            "places",
            include_bytes!("../../../../../contracts/tiles/reference/places.tile"),
        ),
        (
            "photos",
            include_bytes!("../../../../../contracts/tiles/reference/photos.tile"),
        ),
    ] {
        let package = validate_car_package(bytes, crate::MAX_TOTAL_BYTES)?;
        list.push(Offer {
            id,
            name: package.meta.name.clone(),
            description: package.meta.description.clone(),
            theme_color: package.meta.theme_color.clone(),
            manifest_cid: package.meta.manifest_cid.clone(),
            uri: None,
            package: Some(package),
        });
    }
    list.push(Offer {
        id: "minesweeper",
        name: "Minesweeper".into(),
        description: None,
        theme_color: None,
        manifest_cid: GAME_MANIFEST.into(),
        uri: Some(GAME_URI),
        package: None,
    });
    Ok(list)
});

fn catalog() -> Result<&'static [Offer], TileError> {
    CATALOG.as_deref().map_err(Clone::clone)
}

fn unavailable() -> TileError {
    TileError::new(
        TileReasonCode::InvalidState,
        "tile offer is no longer available",
    )
}

fn storage_error(reason: impl ToString) -> TileError {
    TileError::new(TileReasonCode::StoreUnavailable, reason.to_string())
}

impl Offer {
    fn present(&self, registry: &TilesRegistry) -> bool {
        registry.tiles.iter().any(|tile| {
            tile.package_by_cid(&self.manifest_cid).is_some()
                // A bundled tile keeps its origin across owner-approved updates.
                // The new package and the current offer can have different CIDs.
                || matches!(&tile.origin, TileOrigin::Bundled { filename_hint }
                    if self.package.is_some() && filename_hint == &format!("{}.tile", self.id))
                || matches!(&tile.origin, TileOrigin::AtprotoRecord { did, rkey, .. }
                    if self.uri.is_some_and(|uri| uri == format!("at://{did}/ing.dasl.masl/{rkey}")))
        })
    }

    fn resolve(
        &self,
        now_ms: i64,
        fetch: impl FnOnce(&str) -> Result<FetchedAtprotoTile, TileError>,
    ) -> Result<(ValidatedPackage, TileOrigin), TileError> {
        if let Some(package) = &self.package {
            return Ok((
                package.clone(),
                TileOrigin::Bundled {
                    filename_hint: format!("{}.tile", self.id),
                },
            ));
        }
        let fetched = fetch(GAME_URI)?;
        // Ordinary import verifies the bytes against the current record.
        // The offered game also has to match the version we reviewed.
        if fetched.canonical_uri != GAME_URI
            || format!("at://{}/ing.dasl.masl/{}", fetched.did, fetched.rkey) != GAME_URI
            || fetched.record_cid != GAME_RECORD
            || fetched.package.meta.manifest_cid != self.manifest_cid
        {
            return Err(TileError::new(
                TileReasonCode::CidMismatch,
                "public tile changed",
            ));
        }
        Ok((
            fetched.package,
            TileOrigin::AtprotoRecord {
                uri: fetched.canonical_uri,
                did: fetched.did,
                handle_hint: fetched.handle_hint,
                rkey: fetched.rkey,
                record_cid: fetched.record_cid,
                fetched_at_ms: now_ms,
            },
        ))
    }
}

impl RegistryStore {
    fn read_dismissals(&self) -> Result<BTreeSet<String>, TileError> {
        if !probe_real_dir_chain(&self.root, &["tiles"]).map_err(storage_error)? {
            return Ok(BTreeSet::new());
        }
        let path = self.root.join("tiles/dismissed.json");
        match read_regular_nofollow_bounded(&path, 4096) {
            BoundedFileRead::Absent => Ok(BTreeSet::new()),
            BoundedFileRead::Invalid(reason) => Err(storage_error(reason)),
            BoundedFileRead::Present(bytes) => {
                serde_json::from_slice(&bytes).map_err(storage_error)
            }
        }
    }

    /// The tiles to try that aren't in the library: the ones on offer, then the
    /// ones the owner has dismissed.
    pub fn list_offers(
        &self,
        registry: &TilesRegistry,
    ) -> Result<(Vec<&'static Offer>, Vec<&'static Offer>), TileError> {
        let dismissed = self.read_dismissals()?;
        Ok(catalog()?
            .iter()
            .filter(|offer| !offer.present(registry))
            .partition(|offer| !dismissed.contains(offer.id)))
    }

    pub fn dismiss_offer(&self, id: &str, cid: &str) -> Result<(), TileError> {
        self.set_dismissed(id, cid, true)
    }

    /// Puts a dismissed tile back on offer. It adds nothing to the library.
    pub fn restore_offer(&self, id: &str, cid: &str) -> Result<(), TileError> {
        self.set_dismissed(id, cid, false)
    }

    fn set_dismissed(&self, id: &str, cid: &str, dismissed: bool) -> Result<(), TileError> {
        let offer = catalog()?
            .iter()
            .find(|o| o.id == id && o.manifest_cid == cid)
            .ok_or_else(unavailable)?;
        let _lock = self.acquire_lock()?;
        if offer.present(&self.read_registry_strict()?) {
            return Err(unavailable());
        }
        let mut ids = self.read_dismissals()?;
        let changed = if dismissed {
            ids.insert(offer.id.into())
        } else {
            ids.remove(offer.id)
        };
        if changed {
            let bytes = serde_json::to_vec(&ids).map_err(storage_error)?;
            atomic_replace(
                self.root.join("tiles/dismissed.json"),
                &bytes,
                Self::binary_options(),
            )
            .map_err(storage_error)?;
        }
        Ok(())
    }

    pub fn add_offer(
        &self,
        id: &str,
        cid: &str,
        pin: bool,
        now_ms: i64,
    ) -> Result<ImportResult, TileError> {
        let offer = self
            .list_offers(&self.read_registry_strict()?)?
            .0
            .into_iter()
            .find(|o| o.id == id && o.manifest_cid == cid)
            .ok_or_else(unavailable)?;
        // Resolve outside the lock, then recheck after any other client's action.
        let (package, origin) = offer.resolve(now_ms, fetch_public_tile)?;
        let _lock = self.acquire_lock()?;
        let reg = self.read_registry_strict()?;
        if offer.present(&reg) || self.read_dismissals()?.contains(id) {
            return Err(unavailable());
        }
        self.import_locked(reg, package, origin, false, pin, now_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(id: &str) -> &'static Offer {
        catalog().unwrap().iter().find(|o| o.id == id).unwrap()
    }

    fn ids(store: &RegistryStore) -> Vec<&'static str> {
        store
            .list_offers(&store.read_registry_strict().unwrap())
            .unwrap()
            .0
            .iter()
            .map(|o| o.id)
            .collect()
    }

    fn dismissed(store: &RegistryStore) -> Vec<&'static str> {
        store
            .list_offers(&store.read_registry_strict().unwrap())
            .unwrap()
            .1
            .iter()
            .map(|o| o.id)
            .collect()
    }

    #[test]
    fn a_dismissed_offer_comes_back_on_offer_and_is_not_installed() {
        let root = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(root.path());
        let all = ids(&store);
        let (people, body) = (offer("people"), offer("body"));
        for item in [people, body] {
            store.dismiss_offer(item.id, &item.manifest_cid).unwrap();
        }
        assert_eq!(dismissed(&store), ["people", "body"]);
        assert!(store.restore_offer("people", "stale").is_err());
        // A second copy of the same change finds it done.
        for _ in 0..2 {
            store.restore_offer("people", &people.manifest_cid).unwrap();
        }
        let store = RegistryStore::new(root.path());
        assert_eq!(dismissed(&store), ["body"]);
        assert!(ids(&store).contains(&"people"));
        assert!(store.read_registry_strict().unwrap().tiles.is_empty());

        // One that is in the library by another way is neither.
        store
            .import_owner_package(
                body.package.clone().unwrap(),
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                1,
            )
            .unwrap();
        assert!(dismissed(&store).is_empty());
        assert!(store.restore_offer("body", &body.manifest_cid).is_err());
        let tile = store.read_registry_strict().unwrap().tiles[0]
            .tile_id
            .clone();
        store.remove_tile(&tile).unwrap();
        assert_eq!(dismissed(&store), ["body"]);
        store.restore_offer("body", &body.manifest_cid).unwrap();
        assert_eq!(ids(&store), all);
    }

    #[test]
    fn dismissal_is_journal_local_and_removal_reoffers_without_installing() {
        let root = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(root.path());
        let all = ids(&store);
        assert!(!root.path().join("tiles").exists());
        let gib = offer("gib");
        assert!(store.add_offer("gib", "stale", false, 1).is_err());
        assert!(store.dismiss_offer("gib", "stale").is_err());
        for item in [offer("people"), offer("minesweeper")] {
            store.dismiss_offer(item.id, &item.manifest_cid).unwrap();
        }
        let store = RegistryStore::new(root.path());
        assert!(
            store
                .add_offer("people", &offer("people").manifest_cid, false, 1)
                .is_err()
        );
        assert!(!ids(&store).contains(&"people"));
        assert!(!ids(&store).contains(&"minesweeper"));
        assert_eq!(
            store.read_registry_strict().unwrap(),
            TilesRegistry::default()
        );
        let other = tempfile::tempdir().unwrap();
        assert_eq!(ids(&RegistryStore::new(other.path())), all);
        let added = store
            .add_offer("gib", &gib.manifest_cid, false, 1)
            .unwrap()
            .record;
        assert!(!added.is_pinned());
        assert!(added.is_installed());
        assert!(store.add_offer("gib", &gib.manifest_cid, true, 2).is_err());
        assert!(store.dismiss_offer("gib", &gib.manifest_cid).is_err());
        assert!(!ids(&store).contains(&"gib"));
        let body = offer("body");
        store
            .stage_owner_update(&added.tile_id, body.package.clone().unwrap(), None, None, 3)
            .unwrap();
        assert!(!ids(&store).contains(&"body"));
        assert!(
            store
                .add_offer("body", &body.manifest_cid, true, 4)
                .is_err()
        );
        store.approve_update(&added.tile_id, None, 5).unwrap();
        assert!(!ids(&store).contains(&"gib"));
        assert!(!ids(&store).contains(&"body"));
        store.remove_tile(&added.tile_id).unwrap();
        let remaining = ids(&store);
        assert!(remaining.contains(&"gib") && remaining.contains(&"body"));
        assert!(store.read_registry_strict().unwrap().tiles.is_empty());
    }

    #[test]
    fn public_offer_requires_the_reviewed_publisher_and_both_cids() {
        let game = offer("minesweeper");
        let mut record = FetchedAtprotoTile {
            canonical_uri: GAME_URI.into(),
            did: "did:plc:izttpdp3l6vss5crelt5kcux".into(),
            handle_hint: None,
            rkey: "3mcjwwoqjqs2v".into(),
            record_cid: GAME_RECORD.into(),
            package: offer("body").package.clone().unwrap(),
        };
        // A different but valid package cannot replace the reviewed one.
        assert_eq!(
            game.resolve(1, |_| Ok(record.clone())).unwrap_err().code,
            TileReasonCode::CidMismatch
        );
        // Substitute only the already-verified metadata at the fetch boundary.
        record.package.meta.manifest_cid = GAME_MANIFEST.into();
        let (_, origin) = game
            .resolve(1, |uri| {
                assert_eq!(uri, GAME_URI);
                Ok(record.clone())
            })
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(root.path());
        store
            .import_owner_package(
                offer("body").package.clone().unwrap(),
                origin,
                false,
                false,
                1,
            )
            .unwrap();
        assert!(!ids(&store).contains(&"minesweeper"));
        let mut wrong_record = record.clone();
        wrong_record.record_cid = offer("body").manifest_cid.clone();
        assert_eq!(
            game.resolve(1, |_| Ok(wrong_record)).unwrap_err().code,
            TileReasonCode::CidMismatch
        );
        record.did = "did:plc:other".into();
        assert_eq!(
            game.resolve(1, |_| Ok(record)).unwrap_err().code,
            TileReasonCode::CidMismatch
        );
    }
}
