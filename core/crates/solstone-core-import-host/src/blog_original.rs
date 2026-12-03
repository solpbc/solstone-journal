// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A newly requested standalone export copy can be the only work left after deduplication.
use serde_json::Value;
use std::fs;
use std::io;
use std::path::{Component, Path};

/// Only successfully published, journal-held bytes satisfy this request.
pub(super) fn already_kept(journal: &Path, hash: &str) -> Result<bool, String> {
    let imports = journal.join("imports");
    let listing = match fs::read_dir(&imports) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.to_string()),
    };
    for entry in listing {
        let entry = entry.map_err(|e| e.to_string())?;
        let id = entry.file_name();
        let Some(id) = id.to_str() else { continue };
        if !solstone_core_import::import_trash::is_import_id(id)
            || !entry.file_type().map_err(|e| e.to_string())?.is_dir()
        {
            continue;
        }
        let Some(meta) =
            solstone_core_import::read_provenance(journal, id).map_err(|e| e.to_string())?
        else {
            continue;
        };
        if meta.get("keep_original_at_import") != Some(&Value::Bool(true))
            || meta.get("source_hash").and_then(Value::as_str) != Some(hash)
            || !["source_type", "source_hint"]
                .iter()
                .any(|k| meta.get(*k).and_then(Value::as_str) == Some("old_blogs"))
        {
            continue;
        }
        if solstone_core_import::project_import_result(journal, id).status
            != solstone_core_import::ProjectionStatus::Success
        {
            continue;
        }
        let directory = entry.path();
        let stage = meta
            .get("staged_original_v1")
            .and_then(Value::as_str)
            .filter(|leaf| Path::new(leaf).file_name().and_then(|n| n.to_str()) == Some(leaf));
        let preview = meta.get("preview");
        let snapshot = preview
            .and_then(|p| p["relative"].as_str())
            .filter(|relative| {
                let mut parts = Path::new(relative).components();
                let (Some(Component::Normal(dir)), Some(Component::Normal(_)), None) =
                    (parts.next(), parts.next(), parts.next())
                else {
                    return false;
                };
                dir.to_str()
                    .is_some_and(|name| name.starts_with("preview-"))
            });
        // Direct-path imports without a stage or preview copy to originals/<source name>.
        let direct = if stage.is_none() && preview.is_none() {
            meta.get("file_path")
                .and_then(Value::as_str)
                .and_then(|p| Path::new(p).file_name())
                .and_then(|n| n.to_str())
                .map(|n| format!("originals/{n}"))
        } else {
            None
        };
        for name in stage.into_iter().chain(snapshot).chain(direct.as_deref()) {
            let path = solstone_core_journal_io::contained_path(&directory, name)
                .map_err(|e| e.to_string())?;
            if path.try_exists().map_err(|e| e.to_string())?
                && fs::symlink_metadata(&path)
                    .map_err(|e| e.to_string())?
                    .is_file()
                && solstone_core_import::hash_source(&path)
                    .map_err(|e| e.to_string())?
                    .as_str()
                    == hash
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
