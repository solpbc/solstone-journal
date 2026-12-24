// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pause and resume backup without changing any other setting.
//!
//! A pause stops work that reaches the destination (backup runs, verification,
//! prune and media offload); the admission paths read the same flag. Restore
//! and turn off & delete stay available.

use axum::http::StatusCode;
use serde_json::Value;

use crate::{AdmitWrite, BackupWebDeps, admit_write, config, internal_error, response};

pub(crate) const PAUSED_MESSAGE: &str = "journal.window.backup.response.pause.message";

/// Whether the owner paused backup, from an already merged backup section.
pub(crate) fn paused(backup: &serde_json::Map<String, Value>) -> bool {
    solstone_core_backup::backup_paused_at(backup).is_some()
}

pub(crate) fn paused_response() -> axum::response::Response {
    response::error(
        StatusCode::CONFLICT,
        response::Wording::Catalog(PAUSED_MESSAGE),
        "backup_paused",
        response::Wording::Catalog(
            "journal.window.backup.response.backup.refusal.detail.backup.is.paused",
        ),
    )
}

pub(crate) async fn pause(deps: BackupWebDeps) -> axum::response::Response {
    change(deps, true).await
}

pub(crate) async fn resume(deps: BackupWebDeps) -> axum::response::Response {
    change(deps, false).await
}

async fn change(deps: BackupWebDeps, pause: bool) -> axum::response::Response {
    let _guard = match admit_write(&deps.operations, AdmitWrite::IdleOnly) {
        Ok(guard) => guard,
        Err(response) => return response,
    };
    let backup = match config::backup(&deps.journal_root) {
        Ok(backup) => backup,
        Err(error) => return internal_error(error),
    };
    if backup.get("enabled") != Some(&Value::Bool(true)) {
        return response::error(
            StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.backup.is.off",
            ),
        );
    }
    let paused_at = pause.then(|| deps.clock.now_unix());
    if let Err(error) = config::saved(solstone_core_backup::set_backup_paused(
        &deps.journal_root,
        paused_at,
    )) {
        return internal_error(error);
    }
    if pause {
        // A pause ends a backup failure notice without a word.
        solstone_core_backup_runtime::owner_notice::observe(&deps.journal_root);
    }
    crate::get_status(deps).await
}
