// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Finish a provisional restore using the ordinary committed identity signer.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_backup::{Destination, HostedBinding};
use solstone_core_backup_runtime::hosted_runtime::{
    BROKER_TIMEOUT_SECONDS, HttpError, HttpRequest,
};
use solstone_core_backup_runtime::restore::RestoreStop;
use solstone_core_journal_io::JournalRoot;

use crate::{BackupWebDeps, fetch_hosted_credentials, operated_destination, validation};

#[derive(serde::Deserialize, serde::Serialize)]
pub(crate) struct PendingGrant {
    #[serde(default)]
    newer_snapshots: std::collections::BTreeSet<String>,
    pub binding: HostedBinding,
    pub selection: solstone_core_backup_runtime::restore::MobileSelection,
}

pub(crate) fn recorded_source(
    root: &std::path::Path,
) -> Option<solstone_core_journal_io::whole_journal_restore::WholeJournalRestore> {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, WholeJournalRestoreSource, read_whole_journal_restore,
    };
    match read_whole_journal_restore(root) {
        WholeJournalRestoreReadiness::Pending(record)
            if matches!(record.source, WholeJournalRestoreSource::Hosted { .. }) =>
        {
            Some(*record)
        }
        _ => None,
    }
}

pub(crate) fn remember(
    root: &Arc<JournalRoot>,
    grant: &HostedBinding,
    selection: &solstone_core_backup_runtime::restore::MobileSelection,
    newer: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, WholeJournalRestoreSource, read_whole_journal_restore,
    };
    match read_whole_journal_restore(root.canonical_path()) {
        WholeJournalRestoreReadiness::Pending(record)
            if record.source
                == (WholeJournalRestoreSource::Hosted {
                    account_id: grant.account_id.clone(),
                    instance_id: grant.instance_id.clone(),
                    bucket: grant.bucket.clone(),
                    prefix: grant.prefix.clone(),
                })
                && record.snapshot_id == selection.snapshot_id
                && record.subtree == selection.subtree => {}
        _ => return Err("restore_source_mismatch".into()),
    }
    if let Some(previous) = pending(Arc::clone(root))?
        && (previous.selection != *selection || !previous.newer_snapshots.is_subset(newer))
    {
        return Err("restore_history_changed".into());
    }
    let bytes = serde_json::to_vec(&PendingGrant {
        newer_snapshots: newer.clone(),
        binding: grant.clone(),
        selection: selection.clone(),
    })
    .map_err(|_| "restore_failed".to_owned())?;
    solstone_core_journal_io::whole_journal_restore::write_hosted_restore_access(root, &bytes)
        .map_err(|_| "destination_admission_failed".to_owned())
}

pub(crate) fn pending(root: Arc<JournalRoot>) -> Result<Option<PendingGrant>, String> {
    use solstone_core_journal_io::media::MediaDirectory;
    let directory = match MediaDirectory::open(root, std::path::Path::new("health")) {
        Ok(directory) => directory,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("destination_admission_failed".into()),
    };
    match directory
        .read_file_bounded(
            std::ffi::OsStr::new("hosted-restore.json"),
            solstone_core_journal_io::whole_journal_restore::HOSTED_RECOVERY_MAX_BYTES,
        )
        .map_err(|_| "destination_admission_failed".to_owned())?
    {
        None => Ok(None),
        Some(read) if read.complete => {
            serde_json::from_slice(&read.bytes).map_err(|_| "restore_source_mismatch".to_owned())
        }
        _ => Err("restore_source_mismatch".to_owned()),
    }
}

pub(crate) fn forget(root: &JournalRoot) -> Result<(), String> {
    solstone_core_journal_io::whole_journal_restore::write_hosted_restore_access(root, b"null")
        .map_err(|_| "destination_admission_failed".to_owned())
}

pub(crate) fn confirm(
    deps: &BackupWebDeps,
    root: &Arc<JournalRoot>,
    grant: &HostedBinding,
    services: &solstone_core_backup_runtime::BackupServices<'_>,
    paper_key: &str,
) -> Result<(HostedBinding, Destination), RestoreStop> {
    if !grant.is_restore_grant()
        || validation::require_portal_origin(&grant.broker_endpoint, &deps.portal_base).is_err()
    {
        return Err("restore_source_mismatch".into());
    }
    root.revalidate_canonical_binding()
        .map_err(|_| "destination_admission_failed")?;
    #[cfg(unix)]
    let identity = solstone_core_sol_link::committed::load_committed_identity_bound(root);
    #[cfg(not(unix))]
    let identity =
        solstone_core_sol_link::committed::load_committed_identity(root.canonical_path());
    let identity = identity.map_err(|_| "restore_source_mismatch")?;
    if identity.instance_id() != grant.instance_id {
        return Err("restore_source_mismatch".into());
    }
    let nonce = format!(
        "spb-restore-v1/{:x}",
        Sha256::digest(grant.broker_token.as_bytes())
    );
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "restore_failed")?
        .as_secs() as i64;
    let signed = solstone_core_sol_link::home_reach::sign_service_enable_assertion(
        &identity, "spb", &nonce, now,
    )
    .map_err(|_| "restore_failed")?;
    root.revalidate_canonical_binding()
        .map_err(|_| "destination_admission_failed")?;
    let response = deps
        .http
        .execute(&HttpRequest {
            method: "POST".into(),
            url: format!(
                "{}/backup/credentials",
                grant.broker_endpoint.trim_end_matches('/')
            ),
            headers: vec![
                (
                    "Authorization".into(),
                    format!("Bearer {}", grant.broker_token),
                ),
                ("Content-Type".into(), "application/json".into()),
            ],
            body: serde_json::to_vec(
                &json!({"scope":"restore-confirm", "assertion":signed.compact,
            "ca_pubkey":signed.ca_pubkey_pem}),
            )
            .map_err(|_| "restore_failed")?,
            timeout: Duration::from_secs(BROKER_TIMEOUT_SECONDS),
        })
        .map_err(|error| RestoreStop {
            reason: "broker_unreachable",
            error_text: Some(
                match error {
                    HttpError::Timeout => "the hosted backup service timed out",
                    HttpError::Unreachable | HttpError::Other => {
                        "the hosted backup service gave no complete answer"
                    }
                }
                .into(),
            ),
        })?;
    if response.status != 200 {
        return Err(RestoreStop {
            reason: "restore_failed",
            error_text: Some(format!(
                "the hosted backup service answered HTTP {}",
                response.status
            )),
        });
    }
    let body: Value = serde_json::from_slice(&response.body).map_err(|_| "restore_failed")?;
    let token = body
        .get("broker_token")
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty() && t.len() <= 256)
        .ok_or("restore_failed")?;
    let binding = HostedBinding {
        broker_token: token.to_owned(),
        ..grant.clone()
    };
    let creds = fetch_hosted_credentials(deps.http.as_ref(), &binding, "maintenance", deps.version)
        .map_err(|error| RestoreStop {
            reason: error.reason_code(),
            error_text: error.error_text,
        })?;
    let destination = operated_destination(&binding, &creds);
    if creds.supports_recovery_verifier {
        solstone_core_backup_runtime::recovery_verifier::register_if_available(
            root,
            services,
            &binding,
            &destination,
            paper_key,
            &deps.portal_base,
        );
    }
    Ok((binding, destination))
}
