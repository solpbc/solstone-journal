// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the Apple Health card adds to the import page's own preview and start:
//! whether the import fits on the disk, said at the preview and checked again
//! at the start.

use std::path::Path;

use serde_json::{Value, json};
use solstone_core_import::{ImportMetadata, read_import_metadata};
use solstone_core_import_sources::body_space::{
    Space, apple_export_covered_here, apple_space, size_words_localized, too_full_words_localized,
};

use crate::lifecycle::is_apple_card;

/// The space an Apple Health card import needs and has now, from the size its
/// preview read. `None` when the record isn't the card's, has no preview yet,
/// or free space can't be read here, which blocks nothing.
pub(crate) fn space(root: &Path, metadata: &ImportMetadata, size: &Value) -> Option<Space> {
    if !is_apple_card(metadata) {
        return None;
    }
    let xml = size.get("apple_health")?.get("export_bytes")?.as_u64()?;
    apple_space(root, xml, apple_export_covered_here(root).0).ok()
}

/// Add the space line to a card's preview response, beside its size: never
/// inside it, because a start compares sizes and free space moves.
pub(crate) fn add_space(root: &Path, import_id: &str, preview: &mut Value, locale: &str) {
    let Ok(metadata) = read_import_metadata(root, import_id) else {
        return;
    };
    if crate::lifecycle::is_apple_card(&metadata) {
        crate::lifecycle::sweep_ended_apple_uploads(root);
    }
    let Some(space) = space(root, &metadata, &preview["size"]) else {
        return;
    };
    preview["space"] = json!({
        "need": space.need,
        "free": space.free,
        "fits": space.fits,
        "need_words": size_words_localized(locale, space.need),
        "free_words": size_words_localized(locale, space.free),
        "words": (!space.fits).then(|| too_full_words_localized(locale, &space)),
    });
}

/// The words a start is refused with when the import doesn't fit now.
pub(crate) fn refuse_start_for_space(root: &Path, import_id: &str, locale: &str) -> Option<String> {
    let metadata = read_import_metadata(root, import_id).ok()?;
    let size = metadata.get("preview")?.get("size")?.clone();
    let space = space(root, &metadata, &size)?;
    (!space.fits).then(|| too_full_words_localized(locale, &space))
}
