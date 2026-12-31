// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A file that's in the journal's folder already, brought in the way an upload
//! is. From then on it's an import like any other, saved and not started.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use solstone_core_import::{SourceHash, read_import_metadata};

use crate::AppState;
use crate::http::RefusalCopy;
use crate::lifecycle::{
    APPLE_SOURCE, STRAVA_SOURCE, VerifiedFileStageInput, VerifiedSourceFile,
    detect_specific_non_bulk, safe_filename, stage_verified_upload_file, staged_by_client_item,
};
use crate::start_lock::item_turn;

/// How the names of exports end that come as one file. Archives first, then
/// what only an export is, then what almost anything can be.
pub const EXPORT_ENDINGS: &[&str] = &["zip", "dms", "enex", "ics", "atom", "xml", "csv", "json"];

/// The importer that an upload of this file gets when its owner doesn't say.
/// None when it would only come in as a photo, a document, a recording or text.
#[must_use]
pub fn recognized_upload(path: &Path, name: &str) -> Option<&'static str> {
    use solstone_core_import_sources::{apple_export, strava};
    if strava::looks_like_strava_download(path, Some(name)) {
        return Some(STRAVA_SOURCE);
    }
    let is_apple = || {
        apple_export::detect_apple_zip_any_name(path)
            || apple_export::detect_apple_source(path).is_ok_and(|apple| apple)
    };
    crate::bulk::detect(path)
        .or_else(|| is_apple().then_some(APPLE_SOURCE))
        .or_else(|| detect_specific_non_bulk(path))
}

/// What's brought in, and what's known about it.
pub struct KeptFile {
    /// Moved into the import, unless it's refused or was there before.
    pub path: PathBuf,
    pub name: String,
    pub sha256: String,
    /// The same one twice is the same import, as long as that's there.
    pub item: String,
    /// Kept with the import as it is.
    pub context: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Staged {
    pub import_id: String,
    /// False when the import was there before.
    pub new: bool,
}

/// The upload step's own code, and the import that has the file already when
/// that's why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotStaged {
    pub code: String,
    pub import_id: Option<String>,
}

/// Blocks, so it isn't for a task of the web server.
pub fn stage_kept_file(journal: &Path, file: KeptFile) -> Result<Staged, NotStaged> {
    let not = |code: &str| NotStaged {
        code: code.to_owned(),
        import_id: None,
    };
    let filename = safe_filename(&file.name).ok_or_else(|| not("invalid_filename"))?;
    let size = std::fs::metadata(&file.path).map_err(|_| not("file_gone"))?;
    let state = AppState {
        root: journal.to_path_buf(),
        route: None,
    };
    let _turn = item_turn(journal, &file.item).blocking_lock();
    let was_there = staged_by_client_item(journal, &file.item).is_some();
    let outcome = stage_verified_upload_file(
        &state,
        VerifiedFileStageInput {
            filename,
            original_filename: file.name,
            mime_type: None,
            file_size: size.len(),
            precomputed_hash: Some(SourceHash::new(file.sha256)),
            source_file: VerifiedSourceFile::UploadPart(file.path),
            client_item_id: file.item.clone(),
            data: json!({}),
            context: Some(file.context),
            replaces: None,
        },
    );
    if let Some(import_id) = outcome.import_id {
        // Someone else's upload of the same bytes has an item of its own.
        let is_ours = read_import_metadata(journal, &import_id).is_ok_and(|metadata| {
            metadata.get("client_item_id").and_then(Value::as_str) == Some(&file.item)
        });
        return Ok(Staged {
            import_id,
            new: is_ours && !was_there,
        });
    }
    let refused = outcome.response.extensions().get::<RefusalCopy>();
    let said = |key: &str| {
        let body = refused.map(|refused| &refused.body);
        body.and_then(|body| body[key].as_str()).map(str::to_owned)
    };
    Err(NotStaged {
        code: said("kind")
            .or_else(|| said("reason_code"))
            .unwrap_or_else(|| "not_staged".to_owned()),
        import_id: said("import_id"),
    })
}
