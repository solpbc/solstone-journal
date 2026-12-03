// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! File importers whose staging and publication are separated by owner review.

use std::path::Path;

use serde_json::{Value, json};
use solstone_core_import::{
    ImportMetadata, RegistrySource, read_import_metadata, write_import_metadata,
};

use crate::{AppState, preview};

use solstone_core_import::size::BULK_REVIEW_SOURCES;
pub(crate) use solstone_core_import::size::is_bulk_review_source as supported;

pub(crate) fn requires_review(metadata: &ImportMetadata) -> bool {
    supported(metadata.get("source_hint").and_then(Value::as_str))
}

pub(crate) fn detect(path: &Path) -> Option<&'static str> {
    BULK_REVIEW_SOURCES.iter().copied().find(|name| {
        RegistrySource::from_name(name).is_some_and(|source| {
            solstone_core_import_sources::registry::claims(source, path).unwrap_or(false)
        })
    })
}

/// Use the same serialized preview as the review page. Discard and start take the
/// same lock, so an interrupted check cannot recreate an import that was discarded.
/// After process loss, the detail page can always request a fresh preview.
pub(crate) fn begin_check(state: AppState, id: String) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    runtime.spawn(async move {
        let _guard = crate::start_lock::acquire(&state.root, &id).await;
        let Ok(metadata) = read_import_metadata(&state.root, &id) else {
            return;
        };
        if !requires_review(&metadata)
            || solstone_core_import::saved_start::saved_start_state(&metadata, &id)
                != solstone_core_import::saved_start::SavedStartState::Eligible
            || metadata
                .get("preview")
                .is_some_and(|p| p["token"].is_string())
        {
            return;
        }
        let request = json!({
            "import_id": id,
            "path": metadata.get("file_path"),
            "timestamp": metadata.get("source_timestamp"),
        });
        let result = preview::prepare_for_review(
            &state,
            solstone_core_convey_http::window_catalog::ENGLISH,
            request,
        )
        .await;
        if let Err(error) = result
            && let Ok(mut current) = read_import_metadata(&state.root, &id)
        {
            current.insert("bulk_check_error".into(), json!(error.owner_message()));
            if let Err(err) = write_import_metadata(&state.root, &id, &current) {
                log::warn!("record import preview failure: {err}");
            }
        }
    });
}
