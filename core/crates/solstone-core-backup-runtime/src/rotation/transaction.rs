// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Recovery-key publication and resumable exact-original-key revocation.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;
use solstone_core_backup::archive_admission::ArchiveCancellation;
#[cfg(not(target_os = "ios"))]
use solstone_core_backup::load_hosted_binding_stored;
#[cfg(target_os = "ios")]
use solstone_core_backup::load_hosted_binding_stored_at_root;
use solstone_core_backup::{
    PendingExecution, PendingKeyRevocation, StoredHostedBinding, backup_setup_fingerprint,
    candidate_binding, clear_pending_key_revocation_at_root, credential_binding,
    destination_from_config, format_recovery_key_display, generate_recovery_key,
    hold_pass_rotation_lock, replace_recovery_key_at_root, stage_pending_key_revocation_at_root,
};
use solstone_core_journal_config_write::BoundConfigOutcome;
use solstone_core_journal_config_write::DirectoryFlush;
use solstone_core_journal_io::JournalRoot;

use crate::destination::validate_destination;
use crate::engine::BackupServices;
use crate::hosted_runtime::{
    RotateHostedTokenError, confirm_hosted_token_rotation, rotate_hosted_token_at_root,
    same_hosted_storage_coordinates,
};
#[cfg(not(target_os = "ios"))]
use crate::repo::add_recovery_key;
use crate::repo::{capture_rotation_key_id, remove_rotation_key, strict_key_list_absence};
#[cfg(target_os = "ios")]
use crate::runner::ToolRunner;

#[cfg(feature = "test-hooks")]
use super::pause_after_remote_removal;
use super::{
    ROTATION_TIMEOUT_SECONDS, RotationResult, error, map_error, new_key_refused, setup_changed,
    stopped,
};

#[cfg(any(target_os = "ios", test))]
pub(crate) fn admits_journal_root(root: &JournalRoot, journal: &Path) -> bool {
    root.canonical_path() == journal && root.revalidate_canonical_binding().is_ok()
}

#[cfg(all(unix, feature = "test-hooks"))]
struct ParentSyncFaultState {
    target_path: std::path::PathBuf,
    consumed: bool,
}

#[cfg(all(unix, feature = "test-hooks"))]
static PARENT_SYNC_FAULT_HOOK: std::sync::Mutex<Option<ParentSyncFaultState>> =
    std::sync::Mutex::new(None);

#[cfg(all(unix, feature = "test-hooks"))]
pub fn arm_rotation_parent_sync_fault(root: &JournalRoot) -> bool {
    let mut guard = PARENT_SYNC_FAULT_HOOK.lock().unwrap();
    if guard.as_ref().is_some_and(|state| !state.consumed) {
        return false;
    }
    *guard = Some(ParentSyncFaultState {
        target_path: root.canonical_path().to_path_buf(),
        consumed: false,
    });
    true
}

#[cfg(all(unix, feature = "test-hooks"))]
pub fn rotation_parent_sync_fault_observation() -> (bool, bool) {
    let guard = PARENT_SYNC_FAULT_HOOK.lock().unwrap();
    match guard.as_ref() {
        Some(state) => (!state.consumed, state.consumed),
        None => (false, false),
    }
}

/// A fetched capability expires within this attempt; later retries fetch fresh
/// credentials while keeping the same durable key-revocation intent.
struct RotationRunner<'a> {
    inner: &'a dyn crate::runner::ToolRunner,
    credential_deadline: Option<Instant>,
}

impl RotationRunner<'_> {
    fn bounded<'a>(
        &self,
        request: &crate::runner::ToolRequest<'a>,
    ) -> std::io::Result<crate::runner::ToolRequest<'a>> {
        let mut bounded = request.clone();
        bounded.timeout = self.remaining_timeout(request.timeout)?;
        Ok(bounded)
    }

    fn remaining_timeout(&self, timeout: Option<Duration>) -> std::io::Result<Option<Duration>> {
        if let Some(deadline) = self.credential_deadline {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "rotation credential lifetime expired",
                ));
            }
            return Ok(Some(
                timeout.map_or(remaining, |timeout| timeout.min(remaining)),
            ));
        }
        Ok(timeout)
    }
}

impl crate::runner::ToolRunner for RotationRunner<'_> {
    fn run(
        &self,
        request: &crate::runner::ToolRequest<'_>,
    ) -> std::io::Result<crate::runner::ToolOutput> {
        self.inner.run(&self.bounded(request)?)
    }

    fn run_cancellable(
        &self,
        request: &crate::runner::ToolRequest<'_>,
        cancellation: &ArchiveCancellation,
    ) -> std::io::Result<crate::runner::ToolOutput> {
        self.inner
            .run_cancellable(&self.bounded(request)?, cancellation)
    }

    fn cancellation(&self) -> Option<&ArchiveCancellation> {
        self.inner.cancellation()
    }

    #[cfg(target_os = "ios")]
    fn ios_journal_root(&self) -> Option<&Arc<JournalRoot>> {
        self.inner.ios_journal_root()
    }
}

fn is_confirmed_publication(
    pub_receipt: &solstone_core_journal_config_write::BoundConfigPublication,
) -> bool {
    // Windows flushes the staged file and confirms native replacement, but
    // supplies no parent-directory flush. Keep that receipt honest; actual
    // flush and observation failures still block revocation on every platform.
    let flush_ok = match pub_receipt.directory_flush {
        DirectoryFlush::Synced => true,
        DirectoryFlush::Unavailable => cfg!(windows),
        DirectoryFlush::Failed => false,
    };

    flush_ok
        && pub_receipt.durability_uncertainty.is_none()
        && pub_receipt.observation_uncertainty.is_none()
        && pub_receipt.confirmation_refusal.is_none()
}

fn load_stored_binding(journal: &Path, root: &Arc<JournalRoot>) -> Option<StoredHostedBinding> {
    #[cfg(not(target_os = "ios"))]
    {
        let _ = root;
        load_hosted_binding_stored(journal)
    }
    #[cfg(target_os = "ios")]
    {
        let _ = journal;
        load_hosted_binding_stored_at_root(root)
    }
}

fn map_rotate_token_error(err: RotateHostedTokenError) -> RotationResult {
    match err {
        RotateHostedTokenError::Credentials(creds) => {
            let reason = creds.reason_code();
            RotationResult {
                error_text: creds.error_text,
                ..error(reason)
            }
        }
        RotateHostedTokenError::UnsupportedScope => {
            error("broker_error").said("the backup service didn't accept a storage pass change")
        }
        RotateHostedTokenError::BindingChanged => {
            stopped("the link to the backup service changed while the key was being replaced")
        }
        RotateHostedTokenError::WriteFailed => stopped("saving the new backup sign-in"),
        RotateHostedTokenError::RootInvalid => {
            stopped("the journal folder changed while the key was being replaced")
        }
        RotateHostedTokenError::IdentityMismatch => error("binding_invalid")
            .said("the saved backup sign-in doesn't match this journal's identity"),
        RotateHostedTokenError::IdentityMissing | RotateHostedTokenError::RestoreGrant => {
            stopped("proving this journal's identity to the backup service")
        }
    }
}

fn finish_resumed_pass_rotation(
    journal: &Path,
    root: &Arc<JournalRoot>,
    services: &BackupServices<'_>,
    prior_binding: Option<&solstone_core_backup::HostedBinding>,
    result: RotationResult,
) -> RotationResult {
    if result.status != "ok" {
        return result;
    }
    let Some(prior_binding) = prior_binding else {
        return result;
    };
    let Ok(_pass_lock) =
        hold_pass_rotation_lock(root.canonical_path(), services.runner.cancellation())
    else {
        return stopped("waiting for another backup sign-in change to finish");
    };
    #[cfg(target_os = "ios")]
    if !admits_journal_root(root, journal) {
        return stopped("the journal folder changed while the key was being replaced");
    }
    let Some(re_read) = load_stored_binding(journal, root) else {
        return stopped(
            "the link to the backup service disappeared while the key was being replaced",
        );
    };
    if !same_hosted_storage_coordinates(&re_read.binding, prior_binding) {
        return stopped("the link to the backup service changed while the key was being replaced");
    }
    let active_binding = if !re_read.excluded_from_backup {
        match rotate_hosted_token_at_root(root, services, &re_read.binding) {
            Ok(rotated) => rotated,
            Err(err) => return map_rotate_token_error(err),
        }
    } else {
        // Another local caller already swapped the pass while waiting on the lock,
        // possibly before broker promotion completed; confirm it so the prior pass
        // is guaranteed dead before reporting success.
        re_read.binding
    };
    if let Err(err) =
        confirm_hosted_token_rotation(services.http, &active_binding, services.version)
    {
        let reason = err.reason_code();
        return RotationResult {
            error_text: err.error_text,
            ..error(reason)
        };
    }
    result
}

fn clear_intent(
    root: &Arc<JournalRoot>,
    visible_sha: &str,
    candidate: &str,
    pending: &PendingKeyRevocation,
    binding: Option<&solstone_core_backup::HostedBinding>,
) -> RotationResult {
    #[cfg(target_os = "ios")]
    if root.revalidate_canonical_binding().is_err() {
        return stopped("the journal folder changed while the key was being replaced");
    }
    let clear_outcome =
        match clear_pending_key_revocation_at_root(root, visible_sha, pending, binding) {
            Ok(outcome) => outcome,
            Err(_) => return stopped("clearing the note of the key being replaced"),
        };
    match clear_outcome {
        BoundConfigOutcome::Published(ref p) if is_confirmed_publication(p) => {}
        _ => return stopped("clearing the note of the key being replaced"),
    }
    replaced(candidate)
}

fn replaced(candidate: &str) -> RotationResult {
    match format_recovery_key_display(candidate) {
        Ok(display) => RotationResult {
            status: "ok".into(),
            reason_code: None,
            recovery_key: Some(candidate.to_owned()),
            recovery_key_display: Some(display),
            error_text: None,
            keys: None,
        },
        Err(_) => stopped("showing the new key"),
    }
}

/// For a journal that has bundles and no backup. It's one write, and what opened
/// the bundles until now is in it.
fn replace_alone(
    root: &Arc<JournalRoot>,
    visible_sha: &str,
    now: i64,
    answer: Option<&str>,
) -> RotationResult {
    let Ok(new) = generate_recovery_key() else {
        return stopped("making a new key");
    };
    match replace_recovery_key_at_root(root, visible_sha, &new, now, answer) {
        Ok(BoundConfigOutcome::Published(p)) if is_confirmed_publication(&p) => replaced(&new),
        _ => stopped("saving the new key in the journal's settings"),
    }
}

/// Rotate the configured recovery key. No remote or local rollback is performed.
pub(super) fn rotate_recovery_key(
    journal: &Path,
    services: &BackupServices<'_>,
    answer: Option<&str>,
) -> RotationResult {
    #[cfg(all(unix, feature = "test-hooks"))]
    {
        let fault_waiting = {
            let guard = PARENT_SYNC_FAULT_HOOK.lock().unwrap();
            guard.as_ref().is_some_and(|state| {
                !state.consumed
                    && (state.target_path == journal
                        || journal.canonicalize().is_ok_and(|c| c == state.target_path))
            })
        };
        if fault_waiting {
            let (result, consumed) = solstone_core_journal_io::run_with_bound_publication_fault(
                solstone_core_journal_io::BoundPublicationPrimitive::ParentSync,
                1,
                5,
                || execute_rotate_recovery_key(journal, services, answer),
            );
            let mut guard = PARENT_SYNC_FAULT_HOOK.lock().unwrap();
            if let Some(state) = guard.as_mut().filter(|state| {
                state.target_path == journal
                    || journal.canonicalize().is_ok_and(|c| c == state.target_path)
            }) {
                state.consumed = consumed;
            }
            return result;
        }
    }
    execute_rotate_recovery_key(journal, services, answer)
}

pub(crate) fn retry_inventory(
    daily: &[(String, bool)],
    recovery: &[(String, bool)],
    original: &str,
) -> Option<bool> {
    let active = |rows: &[(String, bool)]| rows.iter().position(|(_, current)| *current);
    let d = &daily[active(daily)?].0;
    let r = &recovery[active(recovery)?].0;
    if d == r
        || d == original
        || r == original
        || daily.len() != recovery.len()
        || daily.iter().any(|(id, _)| {
            !crate::repo::full_key_id(id) || !recovery.iter().any(|(other, _)| id == other)
        })
    {
        return None;
    }
    Some(daily.iter().any(|(id, _)| id == original))
}

fn execute_rotate_recovery_key(
    journal: &Path,
    services: &BackupServices<'_>,
    answer: Option<&str>,
) -> RotationResult {
    #[cfg(not(target_os = "ios"))]
    let read = match solstone_core_journal_config::read_journal_config(journal) {
        Ok(read) => read,
        Err(_) => return stopped("reading the journal's backup settings"),
    };
    #[cfg(not(target_os = "ios"))]
    let root = match JournalRoot::open(journal) {
        Ok(root) => Arc::new(root),
        Err(_) => return stopped("opening the journal folder"),
    };

    #[cfg(target_os = "ios")]
    let root = match services.runner.ios_journal_root() {
        Some(root) if admits_journal_root(root, journal) => Arc::clone(root),
        _ => return stopped("opening the journal folder"),
    };
    #[cfg(target_os = "ios")]
    let read = match solstone_core_journal_config::read_journal_config_bound(&root) {
        Ok(read) => read,
        Err(_) => return stopped("reading the journal's backup settings"),
    };

    let (Some(config), Some(mut visible_sha)) = (read.config, read.sha256) else {
        return RotationResult::skipped();
    };

    let Some(backup) = config.get("backup").and_then(Value::as_object) else {
        return RotationResult::skipped();
    };

    // Serialize with server creation and archive adoption, even in builds
    // without the server. A restored journal can lack the local server tree.
    let bindings = solstone_core_backup::recovery_bindings(Some(backup));
    if bindings.contains(&"pds_recovery_bound") {
        return error("pds_recovery_bound");
    }
    let Ok(file) = std::fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.canonical_path().join("config/.pds.lock"))
    else {
        return stopped("opening config/.pds.lock");
    };
    let _lock = match crate::restore_sweep::ServerLock::take(file) {
        Ok(lock) => lock,
        Err(std::fs::TryLockError::WouldBlock) => return error("journal_busy"),
        Err(std::fs::TryLockError::Error(_)) => return stopped("locking config/.pds.lock"),
    };
    if root.revalidate_canonical_binding().is_err() {
        return stopped("the journal folder changed while the key was being replaced");
    }
    match root.canonical_path().join("pds").symlink_metadata() {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return stopped("reading the pds folder"),
        Ok(_) => return error("pds_recovery_bound"),
    }
    // A copy of the journal can have these and not the mark in its settings.
    let bundle_keys = root.canonical_path().join("bundles/keys.age");
    let opens_bundles = match bundle_keys.symlink_metadata() {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            bindings.contains(&"bundles_recovery_bound")
        }
        Err(_) => return stopped("reading the bundles folder"),
        Ok(_) => true,
    };
    let deferred = backup.contains_key("deferred_key_revocation");
    if deferred && backup.contains_key("pending_key_revocation") {
        return setup_changed();
    }
    let pending_intent = match backup
        .get("pending_key_revocation")
        .or_else(|| backup.get("deferred_key_revocation"))
    {
        None => None,
        Some(value) => match PendingKeyRevocation::parse(value) {
            Some(pending) => Some(pending),
            None => return stopped("the note of a key being replaced can't be read"),
        },
    };
    let normalized_backup = solstone_core_backup::merge_backup_config(&config);
    let accepts = |binding: Option<&solstone_core_backup::HostedBinding>| {
        answer.is_none_or(|answer| {
            solstone_core_backup::left_behind_question(&normalized_backup, binding)
                .is_some_and(|(expected, _)| answer == expected)
        })
    };

    let mode = backup.get("mode").and_then(Value::as_str).unwrap_or("byo");
    if !matches!(mode, "byo" | "operated") {
        return stopped("the backup settings name a kind of backup this journal doesn't know");
    }

    let recovery_key = backup.get("recovery_key").and_then(Value::as_str);
    if mode == "byo" && !accepts(None) {
        return setup_changed();
    }
    if mode == "byo" && destination_from_config(backup).is_none() {
        if pending_intent.is_some() && answer.is_none() {
            return setup_changed();
        }
        return match opens_bundles && recovery_key.is_some() {
            true => replace_alone(&root, &visible_sha, services.clock.now_unix(), answer),
            false => RotationResult::skipped(),
        };
    }
    let (Some(daily_key), Some(recovery_key)) = (
        backup.get("daily_key").and_then(Value::as_str),
        recovery_key,
    ) else {
        return RotationResult::skipped();
    };

    let restic = match services.restic_invocation() {
        Ok(inv) => inv,
        Err(reason) => return error(reason),
    };
    #[cfg(target_os = "ios")]
    if matches!(restic, crate::runner::ResticInvocation::Executable(_)) {
        return error("restic_unavailable");
    }

    let timeout = Some(Duration::from_secs(ROTATION_TIMEOUT_SECONDS));
    let mut credential_deadline = None;
    let mut verifier_supported = false;
    let mut resumed_needs_pass_rotation = false;
    let mut publication_answer = answer.map(str::to_owned);

    let (destination, hosted_binding) = match mode {
        "operated" => {
            let Some(stored) = load_stored_binding(journal, &root) else {
                return RotationResult::skipped();
            };
            if !accepts(Some(&stored.binding)) {
                return setup_changed();
            }
            let (binding, credentials) = if pending_intent.is_none() || answer.is_some() {
                if backup_setup_fingerprint(&normalized_backup, Some(&stored.binding)).is_none() {
                    return stopped("the backup's setup can't be told from its settings");
                }
                let Ok(_pass_lock) =
                    hold_pass_rotation_lock(root.canonical_path(), services.runner.cancellation())
                else {
                    return stopped("waiting for another backup sign-in change to finish");
                };
                #[cfg(target_os = "ios")]
                if !admits_journal_root(&root, journal) {
                    return stopped("the journal folder changed while the key was being replaced");
                }
                let Some(fresh_stored) = load_stored_binding(journal, &root) else {
                    return stopped(
                        "the link to the backup service disappeared while the key was being replaced",
                    );
                };
                if !accepts(Some(&fresh_stored.binding)) {
                    return setup_changed();
                }
                if !same_hosted_storage_coordinates(&fresh_stored.binding, &stored.binding) {
                    return stopped(
                        "the link to the backup service changed while the key was being replaced",
                    );
                }
                let rotated =
                    match rotate_hosted_token_at_root(&root, services, &fresh_stored.binding) {
                        Ok(binding) => binding,
                        Err(err) => return map_rotate_token_error(err),
                    };
                #[cfg(target_os = "ios")]
                if !admits_journal_root(&root, journal) {
                    return stopped("the journal folder changed while the key was being replaced");
                }
                let credentials = match crate::hosted_runtime::fetch_hosted_credentials(
                    services.http,
                    &rotated,
                    "maintenance",
                    services.version,
                ) {
                    Ok(creds) => creds,
                    Err(err) => {
                        return RotationResult {
                            error_text: err.error_text.clone(),
                            ..error(err.reason_code())
                        };
                    }
                };
                // The question was answered and checked under the prior pass.
                // Bind the same decision to the pass this operation just saved.
                if answer.is_some() {
                    let Some((fresh, _)) = solstone_core_backup::left_behind_question(
                        &normalized_backup,
                        Some(&rotated),
                    ) else {
                        return setup_changed();
                    };
                    publication_answer = Some(fresh);
                }
                (rotated, credentials)
            } else {
                let binding = stored.binding;
                resumed_needs_pass_rotation = !stored.excluded_from_backup;
                let credentials = match crate::hosted_runtime::fetch_hosted_credentials(
                    services.http,
                    &binding,
                    "maintenance",
                    services.version,
                ) {
                    Ok(creds) => creds,
                    Err(err) => {
                        return RotationResult {
                            error_text: err.error_text.clone(),
                            ..error(err.reason_code())
                        };
                    }
                };
                (binding, credentials)
            };
            verifier_supported = credentials.supports_recovery_verifier;
            let expires = match solstone_core_time::parse_rfc3339(&credentials.expires_at) {
                Ok(expires) => expires.timestamp().as_second(),
                Err(_) => return stopped("the backup service's answer has no usable end time"),
            };
            let remaining = expires.saturating_sub(services.clock.now_unix());
            if remaining <= 0 {
                return stopped("the backup service's credentials had already ended");
            }
            credential_deadline = Instant::now().checked_add(Duration::from_secs(remaining as u64));
            if credential_deadline.is_none() {
                return stopped("the backup service's credentials had already ended");
            }
            let dest = crate::hosted_runtime::operated_destination(&binding, &credentials);
            (dest, Some(binding))
        }
        _ => {
            let Some(dest) = destination_from_config(backup) else {
                return RotationResult::skipped();
            };
            (dest, None)
        }
    };

    let setup_fingerprint =
        match backup_setup_fingerprint(&normalized_backup, hosted_binding.as_ref()) {
            Some(fingerprint) => fingerprint,
            None => return stopped("the backup's setup can't be told from its settings"),
        };
    let execution_credential_binding = if mode == "operated" {
        // The keyed setup identity covers the durable broker credential and
        // binding; temporary access/secret/session-token bytes stay ephemeral.
        setup_fingerprint.clone()
    } else {
        match credential_binding(daily_key, &destination.credentials) {
            Some(binding) => binding,
            None => return stopped("the backup's setup can't be told from its settings"),
        }
    };
    let runner = RotationRunner {
        inner: services.runner,
        credential_deadline,
    };

    let publish_verifier = |candidate: &str| {
        if verifier_supported && let Some(binding) = &hosted_binding {
            let origin = std::env::var("SERVICES_PORTAL_URL")
                .unwrap_or_else(|_| "https://services.solstone.app".to_owned());
            crate::recovery_verifier::register_if_available(
                &root,
                services,
                binding,
                &destination,
                candidate,
                &origin,
            );
        }
    };
    let mut original_location = None;
    let (candidate, pending) = if let Some(parsed) = pending_intent
        .as_ref()
        .filter(|_| answer.is_none())
        .cloned()
    {
        let candidate = recovery_key.to_owned();

        let expected_candidate_binding = candidate_binding(daily_key, &candidate);

        let same_place = parsed.at(mode, &destination);
        let same_setup = parsed.setup_fingerprint.as_deref() == Some(setup_fingerprint.as_str());
        if same_setup
            && (!same_place
                || expected_candidate_binding.as_deref() != Some(&parsed.candidate_binding)
                || execution_credential_binding != parsed.execution.credential_binding)
        {
            return setup_changed();
        }

        // A retry may have new credentials or a regenerated daily key. Prove
        // both current keys against the same inventory before changing the
        // binding. Never use a prefix as the authority to remove a key.
        if !same_setup || deferred {
            if !crate::repo::full_key_id(&parsed.original_key_id) {
                return setup_changed();
            }
            let inventory = |key| {
                let limit = runner
                    .remaining_timeout(timeout)
                    .map_err(|_| Box::new(error("timeout")))?;
                crate::repo::strict_key_list(&runner, &destination, key, restic, limit)
                    .map_err(|err| Box::new(map_error(err, "reading the backup's list of keys")))
            };
            let daily = match inventory(daily_key) {
                Ok(keys) => keys,
                Err(reason) => return *reason,
            };
            let recovery = match inventory(&candidate) {
                Ok(keys) => keys,
                Err(reason) => return *reason,
            };
            let Some(present) = retry_inventory(&daily, &recovery, &parsed.original_key_id) else {
                return setup_changed();
            };
            let away = !same_place && !present;
            if away && (daily.len() != 2 || deferred) {
                return setup_changed();
            }
            let current = PendingKeyRevocation {
                original_key_id: parsed.original_key_id.clone(),
                candidate_binding: match expected_candidate_binding {
                    Some(value) => value,
                    None => return setup_changed(),
                },
                execution: PendingExecution {
                    mode: mode.to_owned(),
                    repository: destination.repository.clone(),
                    backend: destination.backend.clone(),
                    credential_binding: execution_credential_binding,
                },
                setup_fingerprint: Some(setup_fingerprint),
            };
            match solstone_core_backup::rebind_key_revocation_at_root(
                &root,
                &visible_sha,
                &parsed,
                &current,
                hosted_binding.as_ref(),
                away,
            ) {
                Ok(BoundConfigOutcome::Published(p)) if is_confirmed_publication(&p) => {
                    visible_sha = p.candidate_sha256;
                }
                _ => return stopped("saving the new key in the journal's settings"),
            }
            if away {
                publish_verifier(&candidate);
                let result = replaced(&candidate);
                return finish_resumed_pass_rotation(
                    journal,
                    &root,
                    services,
                    hosted_binding
                        .as_ref()
                        .filter(|_| resumed_needs_pass_rotation),
                    result,
                );
            }
            if !present && !cfg!(target_os = "ios") {
                publish_verifier(&candidate);
                let result = clear_intent(
                    &root,
                    &visible_sha,
                    &candidate,
                    &current,
                    hosted_binding.as_ref(),
                );
                return finish_resumed_pass_rotation(
                    journal,
                    &root,
                    services,
                    hosted_binding
                        .as_ref()
                        .filter(|_| resumed_needs_pass_rotation),
                    result,
                );
            }
            if !same_place {
                original_location = Some(parsed);
            }
            (candidate, current)
        } else {
            #[cfg(target_os = "ios")]
            if !admits_journal_root(&root, journal) {
                return stopped("the journal folder changed while the key was being replaced");
            }

            let timeout = match runner.remaining_timeout(timeout) {
                Ok(timeout) => timeout,
                Err(_) => return error("timeout"),
            };

            let verified =
                match validate_destination(&runner, &destination, &candidate, restic, timeout) {
                    Ok(status) => status,
                    Err(_) => return stopped("the backup tool couldn't be started"),
                };
            if !(verified.repo_exists && verified.reason_code == "repo_exists") {
                return new_key_refused(verified);
            }

            #[cfg(target_os = "ios")]
            if !admits_journal_root(&root, journal) {
                return stopped("the journal folder changed while the key was being replaced");
            }

            #[cfg(target_os = "ios")]
            {
                let timeout = match runner.remaining_timeout(timeout) {
                    Ok(timeout) => timeout,
                    Err(_) => return error("timeout"),
                };

                let candidate_id = match capture_rotation_key_id(
                    &runner,
                    &destination,
                    &candidate,
                    restic,
                    timeout,
                ) {
                    Ok(id) => id,
                    Err(_) => return stopped("reading the new key's place in the backup"),
                };
                if candidate_id == parsed.original_key_id {
                    return stopped("the new key is the old one");
                }
            }

            let timeout = match runner.remaining_timeout(timeout) {
                Ok(timeout) => timeout,
                Err(_) => return error("timeout"),
            };

            match strict_key_list_absence(
                &runner,
                &destination,
                daily_key,
                &parsed.original_key_id,
                restic,
                timeout,
            ) {
                Ok(true) if !cfg!(target_os = "ios") => {
                    publish_verifier(&candidate);
                    let result = clear_intent(
                        &root,
                        &visible_sha,
                        &candidate,
                        &parsed,
                        hosted_binding.as_ref(),
                    );
                    return finish_resumed_pass_rotation(
                        journal,
                        &root,
                        services,
                        hosted_binding
                            .as_ref()
                            .filter(|_| resumed_needs_pass_rotation),
                        result,
                    );
                }
                Ok(_) => {}
                Err(err) => return map_error(err, "reading the backup's list of keys"),
            }

            #[cfg(target_os = "ios")]
            if !admits_journal_root(&root, journal) {
                return stopped("the journal folder changed while the key was being replaced");
            }

            let stage_outcome = match stage_pending_key_revocation_at_root(
                &root,
                &visible_sha,
                &candidate,
                &parsed,
                hosted_binding.as_ref(),
                services.clock.now_unix(),
                opens_bundles,
            ) {
                Ok(outcome) => outcome,
                Err(_) => return stopped("saving the new key in the journal's settings"),
            };
            let pub_receipt = match stage_outcome {
                BoundConfigOutcome::Published(p) if is_confirmed_publication(&p) => p,
                _ => return stopped("saving the new key in the journal's settings"),
            };
            visible_sha = pub_receipt.candidate_sha256;

            (candidate, parsed)
        }
    } else {
        #[cfg(target_os = "ios")]
        if !admits_journal_root(&root, journal) {
            return stopped("the journal folder changed while the key was being replaced");
        }

        let timeout = match runner.remaining_timeout(timeout) {
            Ok(timeout) => timeout,
            Err(_) => return error("timeout"),
        };

        if let Some(left) = pending_intent {
            // Another spelling or a copy of the original may still have its
            // old key. Acknowledging a departure never skips a live removal.
            if left.at(mode, &destination) {
                return setup_changed();
            }
            let list = |key| {
                crate::repo::strict_key_list(
                    &runner,
                    &destination,
                    key,
                    restic,
                    runner.remaining_timeout(timeout).ok()?,
                )
                .ok()
            };
            let (Some(daily), Some(recovery)) = (list(daily_key), list(recovery_key)) else {
                return setup_changed();
            };
            if retry_inventory(&daily, &recovery, &left.original_key_id) != Some(false) {
                return setup_changed();
            }
        }
        let old_id =
            match capture_rotation_key_id(&runner, &destination, recovery_key, restic, timeout) {
                Ok(id) => id,
                // This call opens the backup with the recovery key itself.
                Err(crate::repo::RepoError::Key(key)) if key.returncode == 12 => {
                    return RotationResult {
                        error_text: key.error_text,
                        ..error("recovery_key_refused")
                    };
                }
                Err(err) => return map_error(err, "reading the backup's list of keys"),
            };

        let candidate = match generate_recovery_key() {
            Ok(key) => key,
            Err(_) => return stopped("making a new key"),
        };

        #[cfg(target_os = "ios")]
        if !admits_journal_root(&root, journal) {
            return stopped("the journal folder changed while the key was being replaced");
        }

        let timeout = match runner.remaining_timeout(timeout) {
            Ok(timeout) => timeout,
            Err(_) => return error("timeout"),
        };

        #[cfg(not(target_os = "ios"))]
        if let Err(err) = add_recovery_key(
            &runner,
            &destination,
            daily_key,
            &candidate,
            restic,
            timeout,
        ) {
            return map_error(err, "adding the new key to the backup");
        }

        #[cfg(target_os = "ios")]
        let candidate = {
            let authority = match restic {
                crate::runner::ResticInvocation::Callable(a) => a,
                _ => return stopped("the backup tool couldn't be started"),
            };
            let env = match crate::repo::backend(&destination) {
                Ok(e) => e,
                Err(_) => return stopped("reading the journal's backup settings"),
            };
            let timeout = match runner.remaining_timeout(timeout) {
                Ok(timeout) => timeout,
                Err(_) => return error("timeout"),
            };

            let outcome = match crate::ios_callable::add_recovery_key_rotation(
                authority,
                &destination,
                daily_key,
                &candidate,
                &env,
                timeout,
                runner.cancellation(),
            ) {
                Ok(o) => o,
                Err(err) => return map_error(err, "adding the new key to the backup"),
            };

            match outcome {
                crate::ios_callable::AddOutcome::Added => candidate,
                crate::ios_callable::AddOutcome::Resumed(resumed) => {
                    let timeout = match runner.remaining_timeout(timeout) {
                        Ok(timeout) => timeout,
                        Err(_) => return error("timeout"),
                    };

                    let second_outcome = match crate::ios_callable::add_recovery_key_rotation(
                        authority,
                        &destination,
                        daily_key,
                        &resumed,
                        &env,
                        timeout,
                        runner.cancellation(),
                    ) {
                        Ok(o) => o,
                        Err(err) => return map_error(err, "adding the new key to the backup"),
                    };

                    match second_outcome {
                        crate::ios_callable::AddOutcome::Added => resumed,
                        crate::ios_callable::AddOutcome::Resumed(_) => {
                            return stopped("adding the new key to the backup");
                        }
                    }
                }
            }
        };

        #[cfg(target_os = "ios")]
        if !admits_journal_root(&root, journal) {
            return stopped("the journal folder changed while the key was being replaced");
        }

        let timeout = match runner.remaining_timeout(timeout) {
            Ok(timeout) => timeout,
            Err(_) => return error("timeout"),
        };

        let verified =
            match validate_destination(&runner, &destination, &candidate, restic, timeout) {
                Ok(status) => status,
                Err(_) => return stopped("the backup tool couldn't be started"),
            };
        if !(verified.repo_exists && verified.reason_code == "repo_exists") {
            return new_key_refused(verified);
        }

        #[cfg(target_os = "ios")]
        {
            let timeout = match runner.remaining_timeout(timeout) {
                Ok(timeout) => timeout,
                Err(_) => return error("timeout"),
            };

            let candidate_id =
                match capture_rotation_key_id(&runner, &destination, &candidate, restic, timeout) {
                    Ok(id) => id,
                    Err(_) => return stopped("reading the new key's place in the backup"),
                };
            if candidate_id == old_id {
                return stopped("the new key is the old one");
            }
        }

        let candidate_binding = match candidate_binding(daily_key, &candidate) {
            Some(b) => b,
            None => return stopped("making a new key"),
        };

        let pending = PendingKeyRevocation {
            original_key_id: old_id,
            candidate_binding,
            execution: PendingExecution {
                mode: mode.to_owned(),
                repository: destination.repository.clone(),
                backend: destination.backend.clone(),
                credential_binding: execution_credential_binding,
            },
            setup_fingerprint: Some(setup_fingerprint),
        };

        #[cfg(target_os = "ios")]
        if !admits_journal_root(&root, journal) {
            return stopped("the journal folder changed while the key was being replaced");
        }

        let stage_outcome = match solstone_core_backup::stage_replacement_at_root(
            &root,
            &visible_sha,
            &candidate,
            &pending,
            hosted_binding.as_ref(),
            (services.clock.now_unix(), opens_bundles),
            publication_answer.as_deref(),
        ) {
            Ok(outcome) => outcome,
            Err(_) => return stopped("saving the new key in the journal's settings"),
        };
        let pub_receipt = match stage_outcome {
            BoundConfigOutcome::Published(p) if is_confirmed_publication(&p) => p,
            _ => return stopped("saving the new key in the journal's settings"),
        };
        visible_sha = pub_receipt.candidate_sha256;

        (candidate, pending)
    };

    let default_cancel = ArchiveCancellation::new();
    let cancellation = services.runner.cancellation().unwrap_or(&default_cancel);

    #[cfg(target_os = "ios")]
    if !admits_journal_root(&root, journal) {
        return stopped("the journal folder changed while the key was being replaced");
    }

    let binding_exclusion = match hosted_binding.as_ref() {
        Some(binding) => {
            match solstone_core_backup::hold_rotation_binding_at_root(&root, binding) {
                Ok(held) => Some(held),
                Err(_) => {
                    return stopped(
                        "the link to the backup service changed while the key was being replaced",
                    );
                }
            }
        }
        None => None,
    };

    #[cfg(target_os = "ios")]
    if !admits_journal_root(&root, journal) {
        return stopped("the journal folder changed while the key was being replaced");
    }

    let timeout = match runner.remaining_timeout(timeout) {
        Ok(timeout) => timeout,
        Err(_) => return error("timeout"),
    };

    // First publish the key that has already been installed and confirmed.
    // A retry after a lost response sees the same key and can finish retirement.
    publish_verifier(&candidate);
    let removal = remove_rotation_key(
        &runner,
        &destination,
        daily_key,
        &pending.original_key_id,
        restic,
        timeout,
        cancellation,
    );

    #[cfg(feature = "test-hooks")]
    pause_after_remote_removal();

    if binding_exclusion
        .as_ref()
        .is_some_and(|held| held.revalidate().is_err())
    {
        return stopped("the link to the backup service changed while the key was being replaced");
    }
    // Release binding exclusion before clear reacquires config→binding.
    drop(binding_exclusion);

    if let Err(err) = removal {
        return map_error(err, "removing the old key from the backup");
    }

    #[cfg(target_os = "ios")]
    if !admits_journal_root(&root, journal) {
        return stopped("the journal folder changed while the key was being replaced");
    }

    #[cfg(target_os = "ios")]
    {
        let timeout = match runner.remaining_timeout(timeout) {
            Ok(timeout) => timeout,
            Err(_) => return error("timeout"),
        };
        match strict_key_list_absence(
            &runner,
            &destination,
            daily_key,
            &pending.original_key_id,
            restic,
            timeout,
        ) {
            Ok(true) => {}
            Ok(false) => return stopped("the old key is still in the backup"),
            Err(err) => return map_error(err, "reading the backup's list of keys"),
        }
    }

    // A copy of a repository can contain the very same key file. Removing
    // it here says nothing about the original storage.
    let result = if let Some(saved) = original_location {
        match solstone_core_backup::rebind_key_revocation_at_root(
            &root,
            &visible_sha,
            &saved,
            &pending,
            hosted_binding.as_ref(),
            true,
        ) {
            Ok(BoundConfigOutcome::Published(p)) if is_confirmed_publication(&p) => {
                replaced(&candidate)
            }
            _ => stopped("clearing the note of the key being replaced"),
        }
    } else {
        clear_intent(
            &root,
            &visible_sha,
            &candidate,
            &pending,
            hosted_binding.as_ref(),
        )
    };
    finish_resumed_pass_rotation(
        journal,
        &root,
        services,
        hosted_binding
            .as_ref()
            .filter(|_| resumed_needs_pass_rotation),
        result,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Clock, JournalMaintenance};
    use crate::hosted_runtime::{HttpError, HttpRequest, HttpResponse, HttpTransport};
    use crate::rotation::{KeysLeft, rotate_recovery_key};
    use crate::runner::{ToolOutput, ToolRequest, ToolRunner};
    use solstone_core_backup::Destination;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::io;

    #[test]
    fn callable_phase_timeout_uses_remaining_capability_lifetime() {
        let inner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(Vec::new()),
        };
        let runner = RotationRunner {
            inner: &inner,
            credential_deadline: None,
        };
        assert_eq!(runner.remaining_timeout(None).unwrap(), None);
        assert_eq!(
            runner
                .remaining_timeout(Some(Duration::from_secs(300)))
                .unwrap(),
            Some(Duration::from_secs(300))
        );
        let runner = RotationRunner {
            inner: &inner,
            credential_deadline: Some(Instant::now() + Duration::from_secs(3600)),
        };
        let remaining = runner.remaining_timeout(None).unwrap().unwrap();
        assert!(!remaining.is_zero() && remaining <= Duration::from_secs(3600));
        assert!(
            runner
                .remaining_timeout(Some(Duration::from_secs(1)))
                .unwrap()
                .unwrap()
                <= Duration::from_secs(1)
        );
        let runner = RotationRunner {
            inner: &inner,
            credential_deadline: Some(Instant::now()),
        };
        assert_eq!(
            runner
                .remaining_timeout(Some(Duration::from_secs(300)))
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::TimedOut
        );
        assert!(inner.commands.borrow().is_empty());
    }

    struct Script {
        outputs: RefCell<VecDeque<ToolOutput>>,
        commands: RefCell<Vec<Vec<String>>>,
    }
    impl ToolRunner for Script {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            self.commands.borrow_mut().push(
                request
                    .argv
                    .iter()
                    .map(|arg| arg.to_string_lossy().into_owned())
                    .collect(),
            );
            Ok(self.outputs.borrow_mut().pop_front().expect("output"))
        }

        fn run_cancellable(
            &self,
            request: &ToolRequest<'_>,
            _cancellation: &ArchiveCancellation,
        ) -> io::Result<ToolOutput> {
            self.run(request)
        }
    }
    struct Http;
    impl HttpTransport for Http {
        fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            panic!("BYO rotation does not use broker")
        }
    }
    struct TestClock;
    impl Clock for TestClock {
        fn now_unix(&self) -> i64 {
            0
        }
        fn iso_week(&self) -> u8 {
            1
        }
    }
    struct Maintenance;
    impl JournalMaintenance for Maintenance {
        fn full_scan(&self, _: &Path) -> Result<(), crate::engine::JournalMaintenanceError> {
            Ok(())
        }
    }
    fn output(code: i32, stdout: &str) -> ToolOutput {
        ToolOutput {
            returncode: code,
            stdout: stdout.as_bytes().to_vec(),
            stderr: vec![],
        }
    }
    fn journal() -> tempfile::TempDir {
        #[cfg(windows)]
        let journal = match std::env::var_os("SOLSTONE_BACKUP_ROTATION_TEST_ROOT") {
            Some(root) => tempfile::tempdir_in(root).unwrap(),
            None => tempfile::tempdir().unwrap(),
        };
        #[cfg(not(windows))]
        let journal = tempfile::tempdir().unwrap();
        let destination = Destination {
            repository: "repo".into(),
            backend: "s3".into(),
            credentials: serde_json::json!({"access_key_id":"access","secret_access_key":"secret"})
                .as_object()
                .unwrap()
                .clone(),
        };
        solstone_core_backup::set_destination(journal.path(), &destination).unwrap();
        solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
        journal
    }
    fn services<'a>(
        runner: &'a dyn ToolRunner,
        http: &'a dyn HttpTransport,
        clock: &'a TestClock,
        maintenance: &'a Maintenance,
    ) -> BackupServices<'a> {
        BackupServices {
            runner,
            http,
            clock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: None,
            version: "test",
            journal_maintenance: maintenance,
        }
    }
    #[test]
    fn debug_redacts_generated_recovery_key() {
        let rendered = format!(
            "{:?}",
            RotationResult {
                status: "ok".into(),
                reason_code: None,
                recovery_key: Some("RECOVERY_SECRET".into()),
                recovery_key_display: Some("DISPLAY_SECRET".into()),
                error_text: None,
                keys: None,
            }
        );
        assert!(!rendered.contains("RECOVERY_SECRET"));
        assert!(!rendered.contains("DISPLAY_SECRET"));
    }
    #[test]
    fn custody_blocks_backup_only_rotation_before_any_remote_work() {
        for state in [
            "live",
            "restored",
            #[cfg(unix)]
            "unavailable",
        ] {
            let dir = journal();
            let config = dir.path().join("config/journal.json");
            if state == "unavailable" {
                #[cfg(unix)]
                std::os::unix::fs::symlink("unmounted", dir.path().join("pds")).unwrap();
            } else if state == "restored" {
                let mut state: Value =
                    serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
                state["backup"]["pds_recovery_bound"] = true.into();
                std::fs::write(&config, serde_json::to_vec(&state).unwrap()).unwrap();
            } else {
                let live = dir.path().join("pds/live");
                std::fs::create_dir_all(&live).unwrap();
                std::fs::write(
                    live.join("control.json"),
                    br#"{"recovery":"did:key:synthetic"}"#,
                )
                .unwrap();
            }
            let before = std::fs::read(&config).unwrap();
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let result = rotate_recovery_key(
                dir.path(),
                &services(&runner, &Http, &TestClock, &Maintenance),
            );
            assert_eq!(result.status, "error");
            assert_eq!(result.reason_code.as_deref(), Some("pds_recovery_bound"));
            assert!(runner.commands.borrow().is_empty());
            assert_eq!(std::fs::read(config).unwrap(), before);
        }
    }
    /// Marks a journal as one that has bundles.
    fn with_bundles(journal: &Path, has_mark: bool) {
        match has_mark {
            true => {
                solstone_core_backup::set_recovery_key_confirmed(journal, true).unwrap();
                let bound = solstone_core_backup::bind_recovery_key_to_bundles(journal);
                assert!(bound.unwrap().is_ok());
            }
            false => {
                std::fs::create_dir(journal.join("bundles")).unwrap();
                std::fs::write(journal.join("bundles/keys.age"), "sealed").unwrap();
            }
        }
    }

    fn key_of(journal: &Path) -> String {
        let key = solstone_core_backup::journal_recovery_key(journal).unwrap();
        key.unwrap()
    }

    fn earlier(journal: &Path) -> Vec<String> {
        let all = solstone_core_backup::earlier_bundle_secrets(journal).unwrap();
        all.into_iter().map(|one| one.secret).collect()
    }

    /// From the write that has the new key on, and never before it.
    #[test]
    fn what_opens_bundles_comes_with_the_new_key() {
        struct Watched<'a> {
            inner: Script,
            journal: &'a Path,
            before: &'a str,
        }
        impl ToolRunner for Watched<'_> {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                let secret = solstone_core_backup::bundle_secret(self.before);
                let is_new = key_of(self.journal) != self.before;
                assert_eq!(is_new, request.argv[1] == "remove");
                assert_eq!(earlier(self.journal).contains(&secret), is_new);
                self.inner.run(request)
            }
            fn run_cancellable(
                &self,
                request: &ToolRequest<'_>,
                _: &ArchiveCancellation,
            ) -> io::Result<ToolOutput> {
                self.run(request)
            }
        }
        for has_mark in [true, false] {
            let journal = journal();
            with_bundles(journal.path(), has_mark);
            let mut secrets = Vec::new();
            for _ in 0..2 {
                let before = key_of(journal.path());
                let runner = Watched {
                    inner: Script {
                        outputs: RefCell::new(VecDeque::from([
                            output(0, "[{\"id\":\"old\",\"current\":true}]"),
                            output(0, ""),
                            output(0, ""),
                            output(0, ""),
                        ])),
                        commands: RefCell::new(vec![]),
                    },
                    journal: journal.path(),
                    before: &before,
                };
                let services = services(&runner, &Http, &TestClock, &Maintenance);
                let result = rotate_recovery_key(journal.path(), &services);
                assert_eq!(result.status, "ok", "{result:?}");
                assert_eq!(result.recovery_key, Some(key_of(journal.path())));
                secrets.push(solstone_core_backup::bundle_secret(&before));
                assert_eq!(earlier(journal.path()), secrets);
            }
            // They outlive the backup.
            solstone_core_backup::clear_backup_config(journal.path()).unwrap();
            assert_eq!(earlier(journal.path()), secrets);
        }
    }

    /// Without a backup, the key can be changed for the bundles alone, and no
    /// backup tool is needed for it.
    #[test]
    fn bundles_get_a_new_key_without_a_backup() {
        for is_turned_off in [true, false] {
            let journal = journal();
            if is_turned_off {
                solstone_core_backup::clear_backup_config(journal.path()).unwrap();
            } else {
                std::fs::remove_file(journal.path().join("config/journal.json")).unwrap();
                solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
            }
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let services = BackupServices {
                restic: None,
                ..services(&runner, &Http, &TestClock, &Maintenance)
            };
            let before = key_of(journal.path());
            // Nothing needs the key yet.
            let result = rotate_recovery_key(journal.path(), &services);
            assert_eq!(result.status, "skipped");
            assert_eq!(key_of(journal.path()), before);

            with_bundles(journal.path(), true);
            let result = rotate_recovery_key(journal.path(), &services);
            assert_eq!(result.status, "ok", "{result:?}");
            assert_ne!(key_of(journal.path()), before);
            assert_eq!(result.recovery_key, Some(key_of(journal.path())));
            let secret = solstone_core_backup::bundle_secret(&before);
            assert_eq!(earlier(journal.path()), [secret]);
            let confirmed = solstone_core_backup::recovery_key_is_confirmed(journal.path());
            assert!(!confirmed.unwrap());
            assert!(runner.commands.borrow().is_empty());
        }
    }

    /// Neither the new key nor what the old one opens is there without the
    /// other, also when the settings can't be written.
    #[cfg(unix)]
    #[test]
    fn a_change_that_cant_be_written_changes_nothing() {
        use solstone_core_journal_io::{
            BoundPublicationPrimitive as Part, run_with_bound_publication_fault,
        };
        for part in [Part::TempCreate, Part::Write, Part::FileSync, Part::Rename] {
            let journal = journal();
            solstone_core_backup::clear_backup_config(journal.path()).unwrap();
            with_bundles(journal.path(), true);
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let services = services(&runner, &Http, &TestClock, &Maintenance);
            let file = journal.path().join("config/journal.json");
            let before = std::fs::read(&file).unwrap();
            let change = || rotate_recovery_key(journal.path(), &services);
            let (result, is_used) = run_with_bound_publication_fault(part, 1, 28, change);
            assert!(is_used, "{part:?}");
            assert_ne!(result.status, "ok", "{part:?}");
            assert!(result.recovery_key.is_none(), "{part:?}");
            assert_eq!(std::fs::read(&file).unwrap(), before, "{part:?}");
            // Both are in the first thing that's written, and nothing comes
            // after it.
            let (result, is_used) = run_with_bound_publication_fault(part, 2, 28, change);
            assert!(!is_used, "{part:?}");
            assert_eq!(result.status, "ok", "{part:?}");
            assert_eq!(earlier(journal.path()).len(), 1);
        }
    }

    /// The new key is in the settings, and the old one couldn't be taken out of
    /// the backup.
    fn cut_short(journal: &Path) {
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(0, ""),
                output(0, ""),
                output(1, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        let services = services(&runner, &Http, &TestClock, &Maintenance);
        let before = key_of(journal);
        let result = rotate_recovery_key(journal, &services);
        assert_ne!(result.status, "ok");
        assert_ne!(key_of(journal), before);
        let backup = solstone_core_backup::get_backup_config(journal).unwrap();
        assert!(backup["pending_key_revocation"].is_object());
    }

    /// Its owner has the new one already, and that stays so. What opened the
    /// bundles before is there once.
    #[test]
    fn going_on_with_a_change_forgets_nothing() {
        let journal = journal();
        with_bundles(journal.path(), true);
        let old = solstone_core_backup::bundle_secret(&key_of(journal.path()));
        cut_short(journal.path());
        assert_eq!(earlier(journal.path()), std::slice::from_ref(&old));
        let new = key_of(journal.path());
        let said = solstone_core_backup::KeyAnswer::All(new.clone());
        solstone_core_backup::set_recovery_key_confirmed(journal.path(), true).unwrap();
        let right = solstone_core_backup::try_recovery_key(journal.path(), &said, 5).unwrap();
        assert!(right.unwrap());
        let tested = solstone_core_backup::recovery_key_test(journal.path()).unwrap();
        assert!(tested.is_some());

        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(0, "[{\"id\":\"new\",\"current\":true}]"),
            ])),
            commands: RefCell::new(vec![]),
        };
        let services = services(&runner, &Http, &TestClock, &Maintenance);
        let result = rotate_recovery_key(journal.path(), &services);
        assert_eq!(result.recovery_key, Some(new), "{result:?}");
        assert_eq!(earlier(journal.path()), [old]);
        let still = solstone_core_backup::recovery_key_test(journal.path()).unwrap();
        assert_eq!(still, tested);
    }

    #[test]
    fn turning_off_keeps_the_only_key_that_can_finish_the_change() {
        let journal = journal();
        with_bundles(journal.path(), true);
        cut_short(journal.path());
        let saved = key_of(journal.path());
        solstone_core_backup::clear_backup_config(journal.path()).unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let result = rotate_recovery_key(
            journal.path(),
            &services(&runner, &Http, &TestClock, &Maintenance),
        );
        assert_eq!(result.reason_code.as_deref(), Some("backup_setup_changed"));
        assert_eq!(key_of(journal.path()), saved);
        assert!(solstone_core_backup::get_backup_config(journal.path()).unwrap()["pending_key_revocation"].is_object());
    }

    #[test]
    fn only_the_answer_to_this_question_can_leave_a_change_behind() {
        use solstone_core_backup::{
            bundle_secret, clear_backup_config, get_backup_config, left_behind_question,
        };
        for name in ["pending_key_revocation", "deferred_key_revocation"] {
            let journal = journal();
            let path = journal.path();
            with_bundles(path, false);
            let first = key_of(path);
            cut_short(path);
            let second = key_of(path);
            clear_backup_config(path).unwrap();
            let file = path.join("config/journal.json");
            let mut doc: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
            let backup = doc["backup"].as_object_mut().unwrap();
            let mut note = backup.remove("pending_key_revocation").unwrap();
            note["original_key_id"] = "a".repeat(64).into();
            note["execution"]["repository"] = "s3:secret@host/bucket?query".into();
            backup.insert(name.to_owned(), note);
            std::fs::write(&file, serde_json::to_vec(&doc).unwrap()).unwrap();
            let before = get_backup_config(path).unwrap();
            let (answer, place) = left_behind_question(&before, None).unwrap();
            assert!(place.is_empty());
            let mut damaged = before.clone();
            let note = &before[name];
            let array = serde_json::json!([
                note["original_key_id"],
                note["candidate_binding"],
                note["execution"],
                note["setup_fingerprint"]
            ]);
            assert!(PendingKeyRevocation::parse(&array).is_none());
            let mut object = note.clone();
            let e = &note["execution"];
            object["execution"] = serde_json::json!([
                e["mode"],
                e["repository"],
                e["backend"],
                e["credential_binding"]
            ]);
            assert!(PendingKeyRevocation::parse(&object).is_none());
            damaged.insert(
                "destination".into(),
                serde_json::json!({"repository":"s3:other"}),
            );
            assert!(left_behind_question(&damaged, None).is_none());
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let tools = services(&runner, &Http, &TestClock, &Maintenance);
            let change =
                |answer: &str| crate::rotation::rotate_with_answer(path, &tools, Some(answer));
            assert_eq!(
                change("stale").reason_code.as_deref(),
                Some("backup_setup_changed")
            );
            assert_eq!(get_backup_config(path).unwrap(), before);
            assert_eq!(change(&answer).status, "ok");
            let after = get_backup_config(path).unwrap();
            assert!(after.get(name).is_none());
            assert_eq!(
                earlier(path),
                [bundle_secret(&first), bundle_secret(&second)]
            );
            assert_ne!(key_of(path), second);
            assert_eq!(after["confirmed_recovery_key"], false);
            assert_eq!(
                change(&answer).reason_code.as_deref(),
                Some("backup_setup_changed")
            );
            assert!(runner.commands.borrow().is_empty());
        }
    }

    /// With a backup, it's never changed past it.
    #[test]
    fn a_backup_that_cant_be_reached_keeps_the_key() {
        let journal = journal();
        with_bundles(journal.path(), true);
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let services = BackupServices {
            restic: None,
            ..services(&runner, &Http, &TestClock, &Maintenance)
        };
        let before = std::fs::read(journal.path().join("config/journal.json")).unwrap();
        let result = rotate_recovery_key(journal.path(), &services);
        assert_eq!(result.reason_code.as_deref(), Some("restic_unavailable"));
        let after = std::fs::read(journal.path().join("config/journal.json")).unwrap();
        assert_eq!(after, before);
    }

    #[test]
    fn rotation_confirms_local_candidate_before_removing_original() {
        let journal = journal();
        let prior = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(0, ""),
                output(0, ""),
                output(0, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        struct CheckedRemoval<'a> {
            inner: Script,
            journal: &'a Path,
            prior: &'a str,
        }
        impl ToolRunner for CheckedRemoval<'_> {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                if request.argv.get(1).is_some_and(|arg| arg == "remove") {
                    let saved = solstone_core_backup::get_backup_config(self.journal).unwrap();
                    assert_ne!(saved["recovery_key"].as_str(), Some(self.prior));
                    assert_eq!(saved["confirmed_recovery_key"], false);
                    let pending =
                        PendingKeyRevocation::parse(&saved["pending_key_revocation"]).unwrap();
                    assert_eq!(pending.original_key_id, "old");
                    assert_eq!(request.argv[2], "old");
                }
                self.inner.run(request)
            }
            fn run_cancellable(
                &self,
                request: &ToolRequest<'_>,
                _: &ArchiveCancellation,
            ) -> io::Result<ToolOutput> {
                self.run(request)
            }
        }
        let checked = CheckedRemoval {
            inner: runner,
            journal: journal.path(),
            prior: &prior.recovery_key,
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;
        let result = rotate_recovery_key(
            journal.path(),
            &services(&checked, &http, &clock, &maintenance),
        );
        assert_eq!(result.status, "ok");
        let keys = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();
        assert_ne!(keys.recovery_key, prior.recovery_key);
        let config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert_eq!(config["confirmed_recovery_key"], false);
        assert!(config.get("pending_key_revocation").is_none());
        let commands = checked.inner.commands.borrow();
        assert_eq!(
            commands
                .iter()
                .map(|args| args[..2.min(args.len())].join(" "))
                .collect::<Vec<_>>(),
            vec!["key list", "key add", "cat config", "key remove"]
        );
    }
    /// A change that's under way doesn't know of bundles that are bound now. So it
    /// stops, until the new key is in the settings, and that isn't confirmed.
    #[test]
    fn a_change_under_way_never_takes_the_key_from_bundles() {
        struct Binding<'a> {
            inner: Script,
            journal: &'a Path,
            during: &'a str,
            bound: RefCell<Option<bool>>,
        }
        impl ToolRunner for Binding<'_> {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                if self.during.split(' ').eq(request.argv.iter().take(2)) {
                    let bound = solstone_core_backup::bind_recovery_key_to_bundles(self.journal);
                    *self.bound.borrow_mut() = Some(bound.unwrap().is_ok());
                }
                self.inner.run(request)
            }
            fn run_cancellable(
                &self,
                request: &ToolRequest<'_>,
                _: &ArchiveCancellation,
            ) -> io::Result<ToolOutput> {
                self.run(request)
            }
        }
        for (during, binds) in [
            ("key list", true),
            ("key add", true),
            ("cat config", true),
            ("key remove", false),
        ] {
            let journal = journal();
            solstone_core_backup::set_recovery_key_confirmed(journal.path(), true).unwrap();
            let key = || {
                let keys = solstone_core_backup::get_keys(journal.path()).unwrap();
                keys.unwrap().recovery_key
            };
            let before = key();
            let runner = Binding {
                inner: Script {
                    outputs: RefCell::new(VecDeque::from([
                        output(0, "[{\"id\":\"old\",\"current\":true}]"),
                        output(0, ""),
                        output(0, ""),
                        output(0, ""),
                    ])),
                    commands: RefCell::new(vec![]),
                },
                journal: journal.path(),
                during,
                bound: RefCell::new(None),
            };
            let result = rotate_recovery_key(
                journal.path(),
                &services(&runner, &Http, &TestClock, &Maintenance),
            );
            assert_eq!(*runner.bound.borrow(), Some(binds), "{during}");
            assert_eq!(result.status == "ok", !binds, "{during}");
            assert_eq!(key() == before, binds, "{during}");
            let config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
            assert_eq!(config["confirmed_recovery_key"], binds, "{during}");
            let marks = solstone_core_backup::recovery_bindings(Some(&config));
            assert_eq!(!marks.is_empty(), binds, "{during}");
            let commands = runner.inner.commands.borrow();
            let removed = commands.iter().any(|argv| argv[1] == "remove");
            assert_eq!(removed, !binds, "{during}");
        }
    }

    // What restic says when S3 storage doesn't know the credentials. It keeps
    // trying until it's stopped, so the exit is the limit's.
    const REFUSED: &str = "Stat(<config/>) returned error, retrying after 1.3s: Stat: The Access Key Id you provided does not exist in our records.\n";

    /// Each step that can fail names what failed: the storage's credentials,
    /// this journal's own key or the recovery key, and what the tool said.
    #[test]
    fn a_change_that_failed_says_which_key_or_what_the_storage_said() {
        let said = |code, stderr: &str| ToolOutput {
            returncode: code,
            stdout: vec![],
            stderr: stderr.as_bytes().to_vec(),
        };
        let listed = || output(0, "[{\"id\":\"old\",\"current\":true}]");
        let wrong = "Fatal: wrong password or no key found\n";
        for (step, before, failing, reason, text, changing) in [
            (
                "listing, storage",
                vec![],
                said(124, REFUSED),
                "credentials_refused",
                "Access Key Id",
                false,
            ),
            (
                "listing, denied",
                vec![],
                said(
                    1,
                    "Fatal: unable to open config file: Stat: Access Denied\n",
                ),
                "access",
                "Access Denied",
                false,
            ),
            (
                "listing, recovery key",
                vec![],
                said(12, wrong),
                "recovery_key_refused",
                "wrong password",
                false,
            ),
            (
                "adding, storage",
                vec![listed()],
                said(124, REFUSED),
                "credentials_refused",
                "Access Key Id",
                false,
            ),
            (
                "adding, own key",
                vec![listed()],
                said(12, wrong),
                "auth_failed",
                "wrong password",
                false,
            ),
            (
                "checking, storage",
                vec![listed(), output(0, "")],
                said(124, REFUSED),
                "credentials_refused",
                "Access Key Id",
                false,
            ),
            (
                "checking, new key",
                vec![listed(), output(0, "")],
                said(12, wrong),
                "failed",
                "wrong password",
                false,
            ),
            (
                "removing, storage",
                vec![listed(), output(0, ""), output(0, "")],
                said(124, REFUSED),
                "credentials_refused",
                "Access Key Id",
                true,
            ),
            (
                "removing, own key",
                vec![listed(), output(0, ""), output(0, "")],
                said(12, wrong),
                "auth_failed",
                "wrong password",
                true,
            ),
        ] {
            let journal = journal();
            // What the tool said is kept only for an address no key can hide in.
            let config = journal.path().join("config/journal.json");
            let mut state: Value =
                serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
            state["backup"]["destination"]["repository"] = "s3:storage.example/bucket".into();
            std::fs::write(&config, serde_json::to_vec(&state).unwrap()).unwrap();
            let keys = || {
                solstone_core_backup::get_keys(journal.path())
                    .unwrap()
                    .unwrap()
            };
            let old = keys().recovery_key;
            let calls = before.len() + 1;
            let runner = Script {
                outputs: RefCell::new(before.into_iter().chain([failing]).collect()),
                commands: RefCell::new(vec![]),
            };
            let result = rotate_recovery_key(
                journal.path(),
                &services(&runner, &Http, &TestClock, &Maintenance),
            );
            assert_eq!(result.status, "error", "{step}");
            assert_eq!(result.reason_code.as_deref(), Some(reason), "{step}");
            let kept = result.error_text.unwrap();
            assert!(kept.contains(text), "{step}: {kept}");
            assert_eq!(runner.commands.borrow().len(), calls, "{step}");
            // The old key stays the journal's own until the new one is saved.
            let now = keys();
            assert_eq!(now.recovery_key != old, changing, "{step}");
            let left = if changing {
                KeysLeft::Changing
            } else {
                KeysLeft::Unchanged
            };
            assert_eq!(result.keys, Some(left), "{step}");
            for key in [&old, &now.recovery_key, &now.daily_key] {
                assert!(!kept.contains(key.as_str()), "{step}: {kept}");
            }
        }
    }

    #[test]
    fn a_change_the_journal_itself_stopped_names_the_step() {
        let journal = journal();
        let config = journal.path().join("config/journal.json");
        let mut state: Value = serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
        state["backup"]["pending_key_revocation"] = "RECOVERY_SECRET".into();
        std::fs::write(&config, serde_json::to_vec(&state).unwrap()).unwrap();
        let unread = || {
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            rotate_recovery_key(
                journal.path(),
                &services(&runner, &Http, &TestClock, &Maintenance),
            )
        };
        let result = unread();
        assert_eq!(result.reason_code.as_deref(), Some("failed"));
        assert_eq!(
            result.error_text.as_deref(),
            Some("the note of a key being replaced can't be read")
        );
        assert_eq!(result.keys, Some(KeysLeft::Changing));

        // A settings file that can't be read is named, and what it says isn't.
        std::fs::write(&config, "{\"daily_key\": \"DAILY_SECRET\" oops").unwrap();
        let result = unread();
        assert_eq!(
            result.error_text.as_deref(),
            Some("reading the journal's backup settings")
        );
        assert_eq!(result.keys, None);
    }

    #[test]
    fn unconfigured_rotation_skips_without_process_work() {
        let journal = tempfile::tempdir().unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;
        let mut services = services(&runner, &http, &clock, &maintenance);
        services.restic = None;
        assert_eq!(
            rotate_recovery_key(journal.path(), &services).status,
            "skipped"
        );
        assert!(runner.commands.borrow().is_empty());
    }
    #[test]
    fn absent_restic_path_fails_only_after_configuration_check() {
        let journal = journal();
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;
        let mut services = services(&runner, &http, &clock, &maintenance);
        services.restic = None;

        let result = rotate_recovery_key(journal.path(), &services);

        assert_eq!(result.status, "error");
        assert_eq!(result.reason_code.as_deref(), Some("restic_unavailable"));
        assert!(runner.commands.borrow().is_empty());
    }
    #[test]
    fn capture_failure_leaves_local_config_unchanged() {
        let journal = journal();
        let before = std::fs::read(journal.path().join("config/journal.json")).unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([output(12, "")])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;

        assert_eq!(
            rotate_recovery_key(
                journal.path(),
                &services(&runner, &http, &clock, &maintenance)
            )
            .status,
            "error"
        );
        assert_eq!(runner.commands.borrow().len(), 1);
        assert_eq!(
            std::fs::read(journal.path().join("config/journal.json")).unwrap(),
            before
        );
    }
    #[test]
    fn add_failure_leaves_local_config_unchanged() {
        let journal = journal();
        let before = std::fs::read(journal.path().join("config/journal.json")).unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(12, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;

        assert_eq!(
            rotate_recovery_key(
                journal.path(),
                &services(&runner, &http, &clock, &maintenance)
            )
            .status,
            "error"
        );
        assert_eq!(runner.commands.borrow().len(), 2);
        assert_eq!(
            std::fs::read(journal.path().join("config/journal.json")).unwrap(),
            before
        );
    }
    #[test]
    fn verify_failure_keeps_candidate_remote_and_local_config_unchanged() {
        let journal = journal();
        let before = std::fs::read(journal.path().join("config/journal.json")).unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(0, ""),
                output(10, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;

        assert_eq!(
            rotate_recovery_key(
                journal.path(),
                &services(&runner, &http, &clock, &maintenance)
            )
            .status,
            "error"
        );
        assert_eq!(runner.commands.borrow().len(), 3);
        assert_eq!(
            std::fs::read(journal.path().join("config/journal.json")).unwrap(),
            before
        );
    }
    #[test]
    fn nothing_that_needs_the_server_lock_starts_while_a_key_change_runs() {
        struct Meanwhile<'a>(Script, &'a dyn Fn());
        impl ToolRunner for Meanwhile<'_> {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                (self.1)();
                self.0.run(request)
            }
            fn run_cancellable(
                &self,
                request: &ToolRequest<'_>,
                _: &ArchiveCancellation,
            ) -> io::Result<ToolOutput> {
                self.run(request)
            }
        }
        for (removed, status) in [(0, "ok"), (12, "error")] {
            let journal = journal();
            let journal = journal.path();
            let looks = std::cell::Cell::new(0);
            let meanwhile = || {
                looks.set(looks.get() + 1);
                let idle = Script {
                    outputs: RefCell::new(VecDeque::new()),
                    commands: RefCell::new(vec![]),
                };
                let second =
                    rotate_recovery_key(journal, &services(&idle, &Http, &TestClock, &Maintenance));
                assert_eq!(second.reason_code.as_deref(), Some("journal_busy"));
                assert!(crate::restore_sweep::server_lock(journal).is_err());
                assert!(idle.commands.borrow().is_empty());
            };
            let script = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, "[{\"id\":\"old\",\"current\":true}]"),
                    output(0, ""),
                    output(0, ""),
                    output(removed, ""),
                ])),
                commands: RefCell::new(vec![]),
            };
            let first = rotate_recovery_key(
                journal,
                &services(
                    &Meanwhile(script, &meanwhile),
                    &Http,
                    &TestClock,
                    &Maintenance,
                ),
            );
            assert_eq!(first.status, status);
            assert_eq!(looks.get(), 4);
            assert!(crate::restore_sweep::server_lock(journal).is_ok());
        }
    }
    #[test]
    fn remove_failure_keeps_candidate_and_intent_staged_in_local_config() {
        let journal = journal();
        let before_keys = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(0, ""),
                output(0, ""),
                output(12, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;

        let result = rotate_recovery_key(
            journal.path(),
            &services(&runner, &http, &clock, &maintenance),
        );
        assert_eq!(result.status, "error");
        assert!(result.recovery_key.is_none());
        assert_eq!(runner.commands.borrow().len(), 4);

        // Local config has candidate staged with pending revocation
        let after_keys = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();
        assert_ne!(after_keys.recovery_key, before_keys.recovery_key);
        let config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert_eq!(config["confirmed_recovery_key"], false);
        assert!(config.get("pending_key_revocation").is_some());
    }

    #[cfg(unix)]
    #[test]
    fn stage_publication_failure_records_no_remove_key() {
        use solstone_core_journal_io::{
            BoundPublicationPrimitive, run_with_bound_publication_fault,
        };

        let journal = journal();
        let before_keys = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(0, ""),
                output(0, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;

        let (result, fired) =
            run_with_bound_publication_fault(BoundPublicationPrimitive::ParentSync, 1, 5, || {
                rotate_recovery_key(
                    journal.path(),
                    &services(&runner, &http, &clock, &maintenance),
                )
            });
        assert!(fired);
        assert_eq!(result.status, "error");

        // Verify remove_key was NEVER called
        let commands = runner.commands.borrow();
        assert_eq!(
            commands
                .iter()
                .map(|args| args[..2.min(args.len())].join(" "))
                .collect::<Vec<_>>(),
            vec!["key list", "key add", "cat config"]
        );
        drop(commands);

        // Retry without fault successfully stages, removes key, and completes
        let runner_retry = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""), // cat config (validation of staged candidate)
                output(
                    0,
                    "[{\"id\":\"old\",\"current\":false},{\"id\":\"n0\",\"current\":true}]",
                ), // key list (still present remotely)
                output(0, ""), // key remove
            ])),
            commands: RefCell::new(vec![]),
        };
        let retry_result = rotate_recovery_key(
            journal.path(),
            &services(&runner_retry, &http, &clock, &maintenance),
        );
        assert_eq!(retry_result.status, "ok");
        let retry_commands = runner_retry.commands.borrow();
        assert_eq!(
            retry_commands
                .iter()
                .map(|args| args[..2.min(args.len())].join(" "))
                .collect::<Vec<_>>(),
            vec!["cat config", "key list", "key remove"]
        );
        let after_keys = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();
        assert_ne!(after_keys.recovery_key, before_keys.recovery_key);
        let config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert!(config.get("pending_key_revocation").is_none());
    }

    #[cfg(all(test, unix, feature = "full-tests"))]
    #[test]
    fn clear_publication_uncertainty_reports_error_without_inventing_pending_retention() {
        use solstone_core_journal_io::{
            BoundPublicationPrimitive as Primitive, run_with_bound_publication_fault,
            run_with_bound_publication_faults_and_barrier,
        };
        for readback in [false, true] {
            let journal = journal();
            let supervisor = supervisor_of(journal.path());
            let old = solstone_core_backup::get_keys(journal.path())
                .unwrap()
                .unwrap()
                .recovery_key;
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, r#"[{"id":"old","current":true}]"#),
                    output(0, ""),
                    output(0, ""),
                    output(0, ""),
                ])),
                commands: RefCell::new(vec![]),
            };
            let http = Http;
            let clock = TestClock;
            let maintenance = Maintenance;
            let operation = || {
                rotate_recovery_key(
                    journal.path(),
                    &services(&runner, &http, &clock, &maintenance),
                )
            };
            let result = if readback {
                let path = journal.path().join("config/journal.json");
                let (result, consumed, fired) = run_with_bound_publication_faults_and_barrier(
                    [],
                    Primitive::ParentSync,
                    2,
                    move || {
                        // Clear already renamed. Preserve its bytes but replace its
                        // identity before native observation/owner confirmation.
                        let substitute = path.with_file_name("identity-substitute.json");
                        std::fs::copy(&path, &substitute).unwrap();
                        std::fs::rename(substitute, path).unwrap();
                    },
                    operation,
                );
                assert!(fired);
                assert_eq!(consumed, 0);
                result
            } else {
                let (result, fired) =
                    run_with_bound_publication_fault(Primitive::ParentSync, 2, 5, operation);
                assert!(fired);
                result
            };
            assert_eq!(result.status, "error");
            assert!(runner.outputs.borrow().is_empty());
            assert_eq!(
                runner
                    .commands
                    .borrow()
                    .iter()
                    .filter(|command| command.windows(2).any(|words| words == ["key", "remove"]))
                    .count(),
                1
            );
            let visible = solstone_core_backup::get_backup_config(journal.path()).unwrap();
            assert_ne!(visible["recovery_key"].as_str(), Some(old.as_str()));
            assert_eq!(visible["confirmed_recovery_key"], false);
            assert!(
                !visible.contains_key("pending_key_revocation"),
                "clear actually became visible before uncertainty"
            );
            assert!(
                result.recovery_key.is_none(),
                "error result does not invent an owner completion"
            );
            // The old key is out of the backup, so nobody may be told to keep it.
            assert_eq!(result.keys, Some(KeysLeft::Replaced));
            assert_eq!(asked(&supervisor), ["backup:run"]);
        }
    }

    /// With backup on.
    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    fn supervisor_of(journal: &Path) -> std::os::unix::net::UnixListener {
        solstone_core_backup::set_enabled(journal, true).unwrap();
        std::fs::create_dir_all(journal.join("health")).unwrap();
        let socket = journal.join("health/callosum.sock");
        let supervisor = std::os::unix::net::UnixListener::bind(socket).unwrap();
        supervisor.set_nonblocking(true).unwrap();
        supervisor
    }

    /// Which jobs it was asked to start.
    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    fn asked(supervisor: &std::os::unix::net::UnixListener) -> Vec<String> {
        let mut jobs = Vec::new();
        while let Ok((mut asks, _)) = supervisor.accept() {
            asks.set_nonblocking(false).unwrap();
            let line = io::read_to_string(&mut asks).unwrap();
            let line: Value = serde_json::from_str(&line).unwrap();
            jobs.push(line["cmd"][4].as_str().unwrap().to_owned());
        }
        jobs
    }

    /// As long as the old key may open the backup, there's no hurry.
    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn only_a_replaced_key_asks_for_a_backup() {
        for is_replaced in [true, false] {
            let journal = journal();
            let supervisor = supervisor_of(journal.path());
            let removed = output(if is_replaced { 0 } else { 1 }, "");
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, r#"[{"id":"old","current":true}]"#),
                    output(0, ""),
                    output(0, ""),
                    removed,
                ])),
                commands: RefCell::new(vec![]),
            };
            let services = services(&runner, &Http, &TestClock, &Maintenance);
            let result = rotate_recovery_key(journal.path(), &services);
            let (status, keys, jobs): (_, _, &[&str]) = match is_replaced {
                true => ("ok", None, &["backup:run"]),
                false => ("error", Some(KeysLeft::Changing), &[]),
            };
            assert_eq!((result.status.as_str(), result.keys), (status, keys));
            assert_eq!(asked(&supervisor), jobs);
        }
    }

    fn seed_committed_identity(journal: &Path) -> String {
        let ca = solstone_core_sol_link::ca::generate_ca().expect("test CA generates");
        let instance_id =
            solstone_core_sol_link::ca::jid_from_spki(ca.spki_der()).expect("JID derives");
        let ca_dir = journal.join("link/ca");
        std::fs::create_dir_all(&ca_dir).unwrap();
        std::fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        std::fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        std::fs::write(
            journal.join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();
        instance_id
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn expired_hosted_credentials_refuse_before_any_native_work() {
        struct ExpiredHttp;
        impl HttpTransport for ExpiredHttp {
            fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                if body["scope"] == "rotate-token" {
                    return Ok(HttpResponse {
                        status: 200,
                        headers: vec![],
                        body: serde_json::to_vec(&serde_json::json!({
                            "broker_token": "rotated-broker-token"
                        }))
                        .unwrap(),
                    });
                }
                Ok(HttpResponse {status:200,headers:vec![],body:serde_json::to_vec(&serde_json::json!({
                    "access_key_id":"ACCESS","secret_access_key":"SECRET","session_token":"SESSION",
                    "endpoint":"https://s3.example.invalid","expires_at":"1970-01-01T00:00:00Z"
                })).unwrap()})
            }
        }
        let journal = tempfile::tempdir().unwrap();
        let instance_id = seed_committed_identity(journal.path());
        solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
        solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
        solstone_core_backup::save_hosted_binding(
            journal.path(),
            &solstone_core_backup::HostedBinding {
                broker_endpoint: "https://broker.example.invalid".into(),
                account_id: "account".into(),
                instance_id,
                bucket: "bucket".into(),
                prefix: "prefix".into(),
                broker_token: "durable-broker-token".into(),
            },
        )
        .unwrap();
        let before = std::fs::read(journal.path().join("config/journal.json")).unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let http = ExpiredHttp;
        let clock = TestClock;
        let maintenance = Maintenance;
        let result = rotate_recovery_key(
            journal.path(),
            &BackupServices {
                runner: &runner,
                http: &http,
                clock: &clock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: None,
                version: "test",
                journal_maintenance: &maintenance,
            },
        );
        assert_eq!(result.status, "error");
        assert!(runner.commands.borrow().is_empty());
        assert_eq!(
            std::fs::read(journal.path().join("config/journal.json")).unwrap(),
            before
        );
    }

    #[test]
    fn restart_with_valid_pending_and_absent_remote_key_clears_intent() {
        let journal = journal();
        let runner_first = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(0, ""),
                output(0, ""),
                output(12, ""), // remove fails
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;
        let first_result = rotate_recovery_key(
            journal.path(),
            &services(&runner_first, &http, &clock, &maintenance),
        );
        assert_eq!(first_result.status, "error");
        let staged_config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert!(staged_config.get("pending_key_revocation").is_some());

        // On restart, strict_key_list_absence sees old key is already gone
        let runner_second = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""), // cat config (validate destination)
                output(0, "[{\"id\":\"new_id\",\"current\":true}]"), // key list (old id absent!)
            ])),
            commands: RefCell::new(vec![]),
        };
        let second_result = rotate_recovery_key(
            journal.path(),
            &services(&runner_second, &http, &clock, &maintenance),
        );
        assert_eq!(second_result.status, "ok");
        let commands = runner_second.commands.borrow();
        assert_eq!(
            commands
                .iter()
                .map(|args| args[..2.min(args.len())].join(" "))
                .collect::<Vec<_>>(),
            vec!["cat config", "key list"]
        );
        let cleared_config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert!(cleared_config.get("pending_key_revocation").is_none());
    }

    #[test]
    fn changed_setup_requires_two_distinct_keys_and_a_complete_matching_list() {
        let original = "a".repeat(64);
        let daily = vec![
            ("b".repeat(64), true),
            ("c".repeat(64), false),
            (original.clone(), false),
        ];
        let mut recovery = daily.clone();
        recovery[0].1 = false;
        recovery[1].1 = true;
        assert_eq!(retry_inventory(&daily, &recovery, &original), Some(true));
        assert_eq!(retry_inventory(&daily, &daily, &original), None);
        assert_eq!(retry_inventory(&daily, &recovery, &daily[0].0), None);
        assert_eq!(retry_inventory(&daily, &recovery, &recovery[1].0), None);
        recovery[2].0 = "d".repeat(64);
        assert_eq!(retry_inventory(&daily, &recovery, &original), None);
        recovery[2].0.truncate(8);
        let mut short = daily;
        short[2].0.truncate(8);
        assert_eq!(retry_inventory(&short, &recovery, &original), None);
    }

    #[test]
    fn drift_refuses_removal_and_keeps_intent() {
        let journal = journal();
        let runner_first = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(0, ""),
                output(0, ""),
                output(12, ""), // remove fails
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;
        let first_result = rotate_recovery_key(
            journal.path(),
            &services(&runner_first, &http, &clock, &maintenance),
        );
        assert_eq!(first_result.status, "error");

        // Mutate destination repository to simulate drift
        let new_dest = Destination {
            repository: "drifted_repo".into(),
            backend: "s3".into(),
            credentials: serde_json::json!({"access_key_id":"access","secret_access_key":"secret"})
                .as_object()
                .unwrap()
                .clone(),
        };
        solstone_core_backup::set_destination(journal.path(), &new_dest).unwrap();

        let runner_second = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""), // cat config
            ])),
            commands: RefCell::new(vec![]),
        };
        let second_result = rotate_recovery_key(
            journal.path(),
            &services(&runner_second, &http, &clock, &maintenance),
        );
        assert_eq!(second_result.status, "error");
        assert_eq!(
            second_result.reason_code.as_deref(),
            Some("backup_setup_changed")
        );
        let config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert!(config.get("pending_key_revocation").is_some());
        let commands = runner_second.commands.borrow();
        assert!(!commands.iter().any(|c| c.contains(&"remove".to_string())));
    }

    #[test]
    fn malformed_pending_intent_refuses() {
        for intent in [
            Value::Null,
            Value::Bool(false),
            serde_json::json!([]),
            serde_json::json!("pending"),
            serde_json::json!({"original_key_id": ""}),
        ] {
            let journal = journal();
            let config_path = journal.path().join("config/journal.json");
            let mut config_val: Value =
                serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
            config_val["backup"]["pending_key_revocation"] = intent;
            let before = serde_json::to_vec(&config_val).unwrap();
            std::fs::write(&config_path, &before).unwrap();
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let result = rotate_recovery_key(
                journal.path(),
                &services(&runner, &Http, &TestClock, &Maintenance),
            );
            assert_eq!(result.status, "error");
            assert!(runner.commands.borrow().is_empty());
            assert_eq!(std::fs::read(&config_path).unwrap(), before);
        }
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn operated_binding_writer_is_excluded_through_remote_removal() {
        use solstone_core_backup::{HostedBinding, load_hosted_binding, save_hosted_binding};
        use solstone_core_journal_io::{LockOptions, hold_lock};
        use std::sync::{Mutex, mpsc};
        struct Broker;
        impl HttpTransport for Broker {
            fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                if body["scope"] == "rotate-token" {
                    return Ok(HttpResponse {
                        status: 200,
                        headers: vec![],
                        body: serde_json::to_vec(&serde_json::json!({
                            "broker_token": "rotated-token"
                        }))
                        .unwrap(),
                    });
                }
                Ok(HttpResponse { status: 200, headers: vec![], body: serde_json::to_vec(&serde_json::json!({
                    "access_key_id":"ACCESS", "secret_access_key":"SECRET", "session_token":"SESSION",
                    "endpoint":"https://s3.example.invalid", "expires_at":"1970-01-01T00:01:00Z"
                })).unwrap() })
            }
        }
        struct CheckedRemoval {
            script: Script,
            journal: std::path::PathBuf,
            original: HostedBinding,
            changed: HostedBinding,
            writer: Mutex<Option<std::thread::JoinHandle<()>>>,
            release: Mutex<Option<mpsc::Sender<()>>>,
        }
        impl ToolRunner for CheckedRemoval {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                if request
                    .argv
                    .windows(2)
                    .any(|words| words == ["key", "remove"])
                {
                    let journal = self.journal.clone();
                    let changed = self.changed.clone();
                    let (checked_tx, checked_rx) = mpsc::channel();
                    let (release_tx, release_rx) = mpsc::channel();
                    let writer = std::thread::spawn(move || {
                        // This is the same persistent lock used by the production
                        // save/delete writer; a second open must fail immediately.
                        let attempt = hold_lock(
                            journal.join("backup/hosted/binding.json"),
                            LockOptions {
                                timeout: Duration::ZERO,
                                ..LockOptions::default()
                            },
                        );
                        assert!(
                            attempt.is_err(),
                            "remote removal must retain binding exclusion"
                        );
                        checked_tx.send(()).unwrap();
                        release_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                        save_hosted_binding(&journal, &changed).unwrap();
                        assert_eq!(load_hosted_binding(&journal), Some(changed));
                    });
                    checked_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                    assert_eq!(
                        load_hosted_binding(&self.journal),
                        Some(self.original.clone())
                    );
                    *self.writer.lock().unwrap() = Some(writer);
                    *self.release.lock().unwrap() = Some(release_tx);
                }
                self.script.run(request)
            }
            fn run_cancellable(
                &self,
                request: &ToolRequest<'_>,
                _: &ArchiveCancellation,
            ) -> io::Result<ToolOutput> {
                self.run(request)
            }
        }
        let journal = tempfile::tempdir().unwrap();
        let instance_id = seed_committed_identity(journal.path());
        solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
        solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
        let original = HostedBinding {
            broker_endpoint: "https://broker.example.invalid".into(),
            account_id: "account".into(),
            instance_id,
            bucket: "bucket".into(),
            prefix: "prefix".into(),
            broker_token: "original-token".into(),
        };
        save_hosted_binding(journal.path(), &original).unwrap();
        let rotated = HostedBinding {
            broker_token: "rotated-token".into(),
            ..original.clone()
        };
        let runner = CheckedRemoval {
            script: Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, r#"[{"id":"old","current":true}]"#),
                    output(0, ""),
                    output(0, ""),
                    output(0, ""),
                ])),
                commands: RefCell::new(vec![]),
            },
            journal: journal.path().to_path_buf(),
            changed: HostedBinding {
                broker_token: "new-token".into(),
                ..original.clone()
            },
            original: rotated,
            writer: Mutex::new(None),
            release: Mutex::new(None),
        };
        let services = BackupServices {
            runner: &runner,
            http: &Broker,
            clock: &TestClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: None,
            version: "test",
            journal_maintenance: &Maintenance,
        };
        let result = rotate_recovery_key(journal.path(), &services);
        // Release even on failure so that the test owns and joins its worker.
        runner
            .release
            .lock()
            .unwrap()
            .take()
            .expect("remote removal entered")
            .send(())
            .unwrap();
        runner
            .writer
            .lock()
            .unwrap()
            .take()
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(result.status, "ok");
        assert!(runner.script.outputs.borrow().is_empty());
        assert!(
            !solstone_core_backup::get_backup_config(journal.path())
                .unwrap()
                .contains_key("pending_key_revocation")
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn duplicate_key_object_fields_cannot_clear_or_execute_pending_revocation() {
        for listing in [
            r#"[{"id":"old","id":"daily","current":true}]"#,
            r#"[{"id":"old","current":false,"current":true}]"#,
        ] {
            let journal = journal();
            let first = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, r#"[{"id":"old","current":true}]"#),
                    output(0, ""),
                    output(0, ""),
                    output(124, ""),
                ])),
                commands: RefCell::new(vec![]),
            };
            let http = Http;
            let clock = TestClock;
            let maintenance = Maintenance;
            let result = rotate_recovery_key(
                journal.path(),
                &services(&first, &http, &clock, &maintenance),
            );
            assert_eq!(result.reason_code.as_deref(), Some("timeout"));
            let before = std::fs::read(journal.path().join("config/journal.json")).unwrap();
            let second = Script {
                outputs: RefCell::new(VecDeque::from([output(0, ""), output(0, listing)])),
                commands: RefCell::new(vec![]),
            };
            assert_eq!(
                rotate_recovery_key(
                    journal.path(),
                    &services(&second, &http, &clock, &maintenance)
                )
                .status,
                "error"
            );
            assert!(second.outputs.borrow().is_empty());
            assert_eq!(
                std::fs::read(journal.path().join("config/journal.json")).unwrap(),
                before
            );
            assert!(
                !second
                    .commands
                    .borrow()
                    .iter()
                    .any(|command| command.iter().any(|word| word == "add" || word == "remove"))
            );
        }
    }

    #[test]
    fn timeout_124_returns_error_and_keeps_candidate_and_intent() {
        let journal = journal();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, "[{\"id\":\"old\",\"current\":true}]"),
                output(0, ""),
                output(0, ""),
                output(124, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = TestClock;
        let maintenance = Maintenance;
        let result = rotate_recovery_key(
            journal.path(),
            &services(&runner, &http, &clock, &maintenance),
        );
        assert_eq!(result.status, "error");
        assert_eq!(result.reason_code.as_deref(), Some("timeout"));
        let config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert!(config.get("pending_key_revocation").is_some());
        let candidate = config["recovery_key"].clone();
        solstone_core_backup::set_recovery_key_confirmed(journal.path(), true).unwrap();
        let retry = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(
                    0,
                    r#"[{"id":"daily","current":true},{"id":"old","current":false}]"#,
                ),
                output(0, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        assert_eq!(
            rotate_recovery_key(
                journal.path(),
                &services(&retry, &http, &clock, &maintenance)
            )
            .status,
            "ok"
        );
        let after = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert_eq!(after["recovery_key"], candidate);
        assert_eq!(after["confirmed_recovery_key"], true);
        assert!(!after.contains_key("pending_key_revocation"));
        let commands = retry.commands.borrow();
        assert_eq!(
            commands
                .iter()
                .map(|args| args[..2.min(args.len())].join(" "))
                .collect::<Vec<_>>(),
            vec!["cat config", "key list", "key remove"]
        );
        assert_eq!(commands[2][2], "old");
    }

    #[test]
    fn operated_destination_drift_refuses_removal() {
        struct HostedHttp;
        impl HttpTransport for HostedHttp {
            fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
                Ok(HttpResponse {
                    status: 200,
                    headers: vec![],
                    body: serde_json::to_vec(&serde_json::json!({
                        "access_key_id": "key",
                        "secret_access_key": "secret",
                        "session_token": "token",
                        "endpoint": "https://new-broker.example.com",
                        "expires_at": "2026-10-14T00:00:00Z"
                    }))
                    .unwrap(),
                })
            }
        }

        let journal = tempfile::tempdir().unwrap();
        let binding = solstone_core_backup::HostedBinding {
            broker_endpoint: "https://broker.example.com".into(),
            account_id: "acct".into(),
            instance_id: "inst".into(),
            bucket: "mybucket".into(),
            prefix: "myprefix".into(),
            broker_token: "token".into(),
        };
        solstone_core_backup::save_hosted_binding(journal.path(), &binding).unwrap();
        solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
        solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
        let keys = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();

        // Staged intent holds old repository
        let old_repo = "s3:https://old-broker.example.com/mybucket/myprefix".to_string();
        let candidate_bind =
            solstone_core_backup::candidate_binding(&keys.daily_key, &keys.recovery_key).unwrap();
        let setup = solstone_core_backup::backup_setup_fingerprint(
            &solstone_core_backup::get_backup_config(journal.path()).unwrap(),
            Some(&binding),
        )
        .unwrap();
        let pending = PendingKeyRevocation {
            original_key_id: "a".repeat(64),
            candidate_binding: candidate_bind,
            execution: PendingExecution {
                mode: "operated".into(),
                repository: old_repo,
                backend: "s3".into(),
                credential_binding: setup.clone(),
            },
            setup_fingerprint: Some(setup),
        };

        let config_path = journal.path().join("config/journal.json");
        let mut config_val: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        config_val["backup"]["pending_key_revocation"] = serde_json::to_value(&pending).unwrap();
        std::fs::write(&config_path, serde_json::to_vec(&config_val).unwrap()).unwrap();

        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""), // cat config (validation succeeds)
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = HostedHttp;
        let clock = TestClock;
        let maintenance = Maintenance;

        let result = rotate_recovery_key(
            journal.path(),
            &BackupServices {
                runner: &runner,
                http: &http,
                clock: &clock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: None,
                version: "test",
                journal_maintenance: &maintenance,
            },
        );

        assert_eq!(result.status, "error");
        let after_config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert!(after_config.get("pending_key_revocation").is_some());
        let commands = runner.commands.borrow();
        assert!(
            commands.is_empty(),
            "destination drift must refuse before any native work"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn operated_retry_refreshes_ephemeral_credentials_without_adding_another_key() {
        use std::cell::Cell;
        struct RotatingHttp {
            mints: Cell<usize>,
            rotates: Cell<usize>,
        }
        impl HttpTransport for RotatingHttp {
            fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                if body["scope"] == "rotate-token" {
                    self.rotates.set(self.rotates.get() + 1);
                    return Ok(HttpResponse {
                        status: 200,
                        headers: vec![],
                        body: serde_json::to_vec(&serde_json::json!({
                            "broker_token": "rotated-durable-broker-token"
                        }))
                        .unwrap(),
                    });
                }
                let n = self.mints.get() + 1;
                self.mints.set(n);
                Ok(HttpResponse {status:200,headers:vec![],body:serde_json::to_vec(&serde_json::json!({
                    "access_key_id":format!("ACCESS{n}"),"secret_access_key":format!("SECRET{n}"),
                    "session_token":format!("SESSION{n}"),"endpoint":"https://s3.example.invalid",
                    "expires_at":"1970-01-01T00:00:40Z"
                })).unwrap()})
            }
        }
        struct CheckedRunner {
            script: Script,
            token: &'static str,
        }
        impl ToolRunner for CheckedRunner {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                assert_eq!(
                    request
                        .env
                        .get(std::ffi::OsStr::new("AWS_SESSION_TOKEN"))
                        .unwrap(),
                    self.token
                );
                assert!(request.timeout.is_some_and(
                    |timeout| !timeout.is_zero() && timeout <= Duration::from_secs(40)
                ));
                self.script.run(request)
            }

            fn run_cancellable(
                &self,
                request: &ToolRequest<'_>,
                cancellation: &ArchiveCancellation,
            ) -> io::Result<ToolOutput> {
                assert!(!cancellation.is_cancelled());
                self.run(request)
            }
        }
        let journal = tempfile::tempdir().unwrap();
        let instance_id = seed_committed_identity(journal.path());
        solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
        solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
        solstone_core_backup::save_hosted_binding(
            journal.path(),
            &solstone_core_backup::HostedBinding {
                broker_endpoint: "https://broker.example.invalid".into(),
                account_id: "account".into(),
                instance_id,
                bucket: "bucket".into(),
                prefix: "prefix".into(),
                broker_token: "durable-broker-token".into(),
            },
        )
        .unwrap();
        let first = CheckedRunner {
            token: "SESSION1",
            script: Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, r#"[{"id":"old","current":true}]"#),
                    output(0, ""),
                    output(0, ""),
                    output(124, ""),
                ])),
                commands: RefCell::new(vec![]),
            },
        };
        let http = RotatingHttp {
            mints: Cell::new(0),
            rotates: Cell::new(0),
        };
        let clock = TestClock;
        let maintenance = Maintenance;
        let services = |runner| BackupServices {
            runner,
            http: &http,
            clock: &clock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: None,
            version: "test",
            journal_maintenance: &maintenance,
        };
        let first_result = rotate_recovery_key(journal.path(), &services(&first));
        assert_eq!(first_result.status, "error");
        assert_eq!(first_result.reason_code.as_deref(), Some("timeout"));
        assert!(first.script.outputs.borrow().is_empty());
        let staged = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert!(PendingKeyRevocation::parse(&staged["pending_key_revocation"]).is_some());
        let candidate = staged["recovery_key"].clone();
        solstone_core_backup::set_recovery_key_confirmed(journal.path(), true).unwrap();
        let second = CheckedRunner {
            token: "SESSION2",
            script: Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, ""),
                    output(
                        0,
                        r#"[{"id":"old","current":false},{"id":"daily","current":true}]"#,
                    ),
                    output(0, ""),
                ])),
                commands: RefCell::new(vec![]),
            },
        };
        assert_eq!(
            rotate_recovery_key(journal.path(), &services(&second)).status,
            "ok"
        );
        assert_eq!(http.mints.get(), 2);
        assert_eq!(
            http.rotates.get(),
            1,
            "retry of post-upgrade pending revocation must not re-rotate pass"
        );
        let final_config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert_eq!(final_config["recovery_key"], candidate);
        assert_eq!(final_config["confirmed_recovery_key"], true);
        assert!(!final_config.contains_key("pending_key_revocation"));
        assert!(
            !second
                .script
                .commands
                .borrow()
                .iter()
                .any(|command| command.windows(2).any(|words| words == ["key", "add"]))
        );
        let serialized = serde_json::to_string(&staged).unwrap();
        for temporary in ["ACCESS1", "SECRET1", "SESSION1"] {
            assert!(!serialized.contains(temporary));
        }
    }
    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn native_publication_failures_preserve_keys_and_retry_exact_original() {
        use solstone_core_journal_io::atomic::run_with_windows_detailed_atomic_faults;
        for step in ["fsync-file", "rename", "post-publication-observation"] {
            let journal = journal();
            let prior = solstone_core_backup::get_keys(journal.path())
                .unwrap()
                .unwrap();
            let first = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, r#"[{"id":"old","current":true}]"#),
                    output(0, ""),
                    output(0, ""),
                ])),
                commands: RefCell::new(vec![]),
            };
            let (result, attempted, _) =
                run_with_windows_detailed_atomic_faults([(step, 1, 1117)], || {
                    rotate_recovery_key(
                        journal.path(),
                        &services(&first, &Http, &TestClock, &Maintenance),
                    )
                });
            assert!(attempted.contains(&step));
            assert_eq!(result.status, "error");
            assert!(first.outputs.borrow().is_empty());
            assert!(
                !first
                    .commands
                    .borrow()
                    .iter()
                    .any(|args| args.get(1).is_some_and(|arg| arg == "remove"))
            );
            let config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
            let visible = step == "post-publication-observation";
            assert_eq!(config.contains_key("pending_key_revocation"), visible);
            if !visible {
                assert_eq!(
                    config["recovery_key"].as_str(),
                    Some(prior.recovery_key.as_str())
                );
            }
            let outputs = if visible {
                vec![
                    output(0, ""),
                    output(
                        0,
                        r#"[{"id":"old","current":false},{"id":"daily","current":true}]"#,
                    ),
                    output(0, ""),
                ]
            } else {
                vec![
                    output(0, r#"[{"id":"old","current":true}]"#),
                    output(0, ""),
                    output(0, ""),
                    output(0, ""),
                ]
            };
            let retry = Script {
                outputs: RefCell::new(outputs.into()),
                commands: RefCell::new(vec![]),
            };
            assert_eq!(
                rotate_recovery_key(
                    journal.path(),
                    &services(&retry, &Http, &TestClock, &Maintenance)
                )
                .status,
                "ok"
            );
            assert!(retry.outputs.borrow().is_empty());
            let commands = retry.commands.borrow();
            assert_eq!(commands.last().unwrap()[..3], ["key", "remove", "old"]);
            if visible {
                assert!(
                    !commands
                        .iter()
                        .any(|args| args.get(1).is_some_and(|arg| arg == "add"))
                );
            }
            assert!(
                !solstone_core_backup::get_backup_config(journal.path())
                    .unwrap()
                    .contains_key("pending_key_revocation")
            );
        }
    }

    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn native_clear_uncertainty_is_error_after_original_removal() {
        use solstone_core_journal_io::atomic::run_with_windows_detailed_atomic_faults;
        for step in ["fsync-file", "post-publication-observation"] {
            let journal = journal();
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, r#"[{"id":"old","current":true}]"#),
                    output(0, ""),
                    output(0, ""),
                    output(0, ""),
                ])),
                commands: RefCell::new(vec![]),
            };
            let (result, attempted, _) =
                run_with_windows_detailed_atomic_faults([(step, 2, 1117)], || {
                    rotate_recovery_key(
                        journal.path(),
                        &services(&runner, &Http, &TestClock, &Maintenance),
                    )
                });
            assert!(attempted.contains(&step));
            assert_eq!(result.status, "error");
            assert!(result.recovery_key.is_none());
            assert!(runner.outputs.borrow().is_empty());
            assert_eq!(
                runner.commands.borrow().last().unwrap()[..3],
                ["key", "remove", "old"]
            );
            let config = solstone_core_backup::get_backup_config(journal.path()).unwrap();
            assert_eq!(
                config.contains_key("pending_key_revocation"),
                step == "fsync-file"
            );
            assert_eq!(config["confirmed_recovery_key"], false);
            if step == "fsync-file" {
                let retry = Script {
                    outputs: RefCell::new(VecDeque::from([
                        output(0, ""),
                        output(0, r#"[{"id":"daily","current":true}]"#),
                    ])),
                    commands: RefCell::new(vec![]),
                };
                assert_eq!(
                    rotate_recovery_key(
                        journal.path(),
                        &services(&retry, &Http, &TestClock, &Maintenance)
                    )
                    .status,
                    "ok"
                );
                assert!(retry.outputs.borrow().is_empty());
                assert_eq!(retry.commands.borrow().len(), 2);
            }
        }
    }
    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(windows)]
    #[test]
    #[ignore = "requires native restic; set SOLSTONE_NATIVE_RESTIC and a fixture root"]
    fn native_restic_publication_failure_keeps_original_and_resumes_saved_candidate() {
        use solstone_core_journal_io::atomic::run_with_windows_detailed_atomic_faults;
        use std::io::Write;
        use std::process::{Command, Stdio};
        // Exercise actual restic keys without changing the production runner's
        // signed-package admission. This is a transaction/filesystem proof.
        struct NativeRestic;
        impl ToolRunner for NativeRestic {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                assert!(request.pass_fds.is_empty());
                let mut child = Command::new(&request.program)
                    .arg("--no-cache")
                    .args(&request.argv)
                    .env_clear()
                    .envs(&request.env)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()?;
                if let Some(bytes) = &request.stdin {
                    child.stdin.take().unwrap().write_all(bytes)?;
                }
                let output = child.wait_with_output()?;
                Ok(ToolOutput {
                    returncode: output.status.code().unwrap_or(-1),
                    stdout: output.stdout,
                    stderr: output.stderr,
                })
            }
            fn run_cancellable(
                &self,
                request: &ToolRequest<'_>,
                _: &ArchiveCancellation,
            ) -> io::Result<ToolOutput> {
                self.run(request)
            }
        }
        let restic = std::env::var_os("SOLSTONE_NATIVE_RESTIC").expect("native restic required");
        let restic = Path::new(&restic);
        let journal = journal();
        let mut destination = solstone_core_backup::get_destination(journal.path())
            .unwrap()
            .unwrap();
        // Restic's local fixture ignores the synthetic backend credentials.
        destination.repository = journal
            .path()
            .join("repository")
            .to_string_lossy()
            .into_owned();
        solstone_core_backup::set_destination(journal.path(), &destination).unwrap();
        let prior = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();
        let runner = NativeRestic;
        let timeout = Some(Duration::from_secs(60));
        crate::repo::init_repository(
            &runner,
            &destination,
            &prior.daily_key,
            &prior.recovery_key,
            restic,
        )
        .unwrap();
        let original_id =
            capture_rotation_key_id(&runner, &destination, &prior.recovery_key, restic, timeout)
                .unwrap();
        let daily_id =
            capture_rotation_key_id(&runner, &destination, &prior.daily_key, restic, timeout)
                .unwrap();
        let mut services = services(&runner, &Http, &TestClock, &Maintenance);
        services.restic = Some(restic.into());
        let (failed, attempted, _) = run_with_windows_detailed_atomic_faults(
            [("post-publication-observation", 1, 1117)],
            || rotate_recovery_key(journal.path(), &services),
        );
        assert!(attempted.contains(&"post-publication-observation"));
        assert_eq!(failed.status, "error");
        let staged = solstone_core_backup::get_keys(journal.path())
            .unwrap()
            .unwrap();
        for key in [&prior.recovery_key, &prior.daily_key, &staged.recovery_key] {
            assert_eq!(
                validate_destination(&runner, &destination, key, restic, timeout)
                    .unwrap()
                    .reason_code,
                "repo_exists"
            );
        }
        let pending = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert_eq!(
            PendingKeyRevocation::parse(&pending["pending_key_revocation"])
                .unwrap()
                .original_key_id,
            original_id
        );
        assert_eq!(rotate_recovery_key(journal.path(), &services).status, "ok");
        assert_eq!(
            solstone_core_backup::get_keys(journal.path())
                .unwrap()
                .unwrap()
                .recovery_key,
            staged.recovery_key
        );
        assert!(
            strict_key_list_absence(
                &runner,
                &destination,
                &prior.daily_key,
                &original_id,
                restic,
                timeout
            )
            .unwrap()
        );
        assert!(
            !strict_key_list_absence(
                &runner,
                &destination,
                &prior.daily_key,
                &daily_id,
                restic,
                timeout
            )
            .unwrap()
        );
        assert_eq!(
            validate_destination(&runner, &destination, &prior.recovery_key, restic, timeout)
                .unwrap()
                .reason_code,
            "auth_failed"
        );
        assert_eq!(
            validate_destination(&runner, &destination, &staged.recovery_key, restic, timeout)
                .unwrap()
                .reason_code,
            "repo_exists"
        );
        assert!(
            !solstone_core_backup::get_backup_config(journal.path())
                .unwrap()
                .contains_key("pending_key_revocation")
        );
    }

    #[test]
    fn admitted_root_rejects_mismatched_journal_path() {
        let dir_a = tempfile::tempdir().unwrap();
        let dir_b = tempfile::tempdir().unwrap();
        let root_a = JournalRoot::open(dir_a.path()).unwrap();
        assert!(admits_journal_root(&root_a, root_a.canonical_path()));
        assert!(!admits_journal_root(&root_a, dir_b.path()));
    }

    #[test]
    #[cfg(all(unix, feature = "test-hooks"))]
    fn cross_thread_rotation_parent_sync_fault_consumed() {
        let journal = journal();
        let root = JournalRoot::open(journal.path()).unwrap();
        assert!(arm_rotation_parent_sync_fault(&root));
        assert!(!arm_rotation_parent_sync_fault(&root));
        assert_eq!(rotation_parent_sync_fault_observation(), (true, false));

        let journal_path = journal.path().to_path_buf();
        let handle = std::thread::spawn(move || {
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, "[{\"id\":\"old\",\"current\":true}]"),
                    output(0, ""),
                    output(0, ""),
                ])),
                commands: RefCell::new(vec![]),
            };
            let http = Http;
            let clock = TestClock;
            let maintenance = Maintenance;
            let services = services(&runner, &http, &clock, &maintenance);
            rotate_recovery_key(&journal_path, &services)
        });

        let result = handle.join().unwrap();
        assert_eq!(result.status, "error");
        assert_eq!(result.reason_code.as_deref(), Some("failed"));
        assert_eq!(rotation_parent_sync_fault_observation(), (false, true));
    }

    fn verify_rotate_assertion(
        body: &Value,
        account_id: &str,
        instance_id: &str,
        presented_token: &str,
    ) {
        use base64::Engine as _;
        let request_id = body["request_id"].as_str().expect("request_id present");
        assert_eq!(request_id.len(), 32);
        let assertion = body["assertion"].as_str().expect("assertion present");
        let ca_pubkey_pem = body["ca_pubkey"].as_str().expect("ca_pubkey present");
        let claims = solstone_core_sol_link::home_reach::decode_service_enable_claims(assertion)
            .expect("assertion decodes");
        assert_eq!(claims["service"], "spb");
        assert_eq!(claims["instance_id"], instance_id);
        assert_eq!(claims["iss"], format!("home:{instance_id}"));
        let expected_nonce = crate::hosted_runtime::rotate_token_nonce(
            &solstone_core_backup::HostedBinding {
                broker_endpoint: "https://broker.example.invalid".into(),
                account_id: account_id.to_owned(),
                instance_id: instance_id.to_owned(),
                bucket: "bucket".into(),
                prefix: "prefix/".into(),
                broker_token: presented_token.to_owned(),
            },
            request_id,
        )
        .expect("nonce derives");
        assert_eq!(claims["nonce"], expected_nonce);
        let (signing_input, sig_b64) = assertion.rsplit_once('.').expect("compact JWS");
        let sig_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(sig_b64)
            .expect("sig base64");
        assert_eq!(sig_bytes.len(), 64);
        let pem_body: String = ca_pubkey_pem
            .trim()
            .strip_prefix("-----BEGIN PUBLIC KEY-----")
            .expect("PEM header")
            .strip_suffix("-----END PUBLIC KEY-----")
            .expect("PEM footer")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let spki = base64::engine::general_purpose::STANDARD
            .decode(pem_body)
            .expect("SPKI base64");
        const P256_SPKI_PREFIX: &[u8] = &[
            0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06,
            0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00,
        ];
        assert!(spki.starts_with(P256_SPKI_PREFIX));
        let raw_pubkey = &spki[P256_SPKI_PREFIX.len()..];
        ring::signature::UnparsedPublicKey::new(
            &ring::signature::ECDSA_P256_SHA256_FIXED,
            raw_pubkey,
        )
        .verify(signing_input.as_bytes(), &sig_bytes)
        .expect("ES256 CA signature must verify");
    }

    #[test]
    fn fresh_operated_rotation_swaps_and_saves_pass_before_maintenance_and_handles_crash_retry() {
        use solstone_core_backup::{
            HostedBinding, load_hosted_binding_stored, save_hosted_binding_with_isolation,
        };
        struct SequencedBroker {
            journal: std::path::PathBuf,
            instance_id: String,
            fail_first_maintenance: std::cell::Cell<bool>,
            calls: RefCell<Vec<(String, String)>>,
        }
        impl HttpTransport for SequencedBroker {
            fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
                let auth = request
                    .headers
                    .iter()
                    .find(|(k, _)| k == "Authorization")
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default();
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                let scope = body["scope"].as_str().unwrap_or("").to_owned();
                self.calls.borrow_mut().push((scope.clone(), auth.clone()));
                match scope.as_str() {
                    "rotate-token" => {
                        let presented = auth.strip_prefix("Bearer ").unwrap_or("");
                        verify_rotate_assertion(&body, "acct-1", &self.instance_id, presented);
                        let next = match auth.as_str() {
                            "Bearer T1_SECRET" => "T2_SECRET",
                            "Bearer T2_SECRET" => "T3_SECRET",
                            _ => "T4_SECRET",
                        };
                        Ok(HttpResponse {
                            status: 200,
                            headers: vec![],
                            body: serde_json::to_vec(&serde_json::json!({ "broker_token": next }))
                                .unwrap(),
                        })
                    }
                    "maintenance" => {
                        // By the time maintenance is sent, binding.json on disk must already hold
                        // the newly rotated token with excluded_from_backup: true.
                        let on_disk = load_hosted_binding_stored(&self.journal).unwrap();
                        assert!(on_disk.excluded_from_backup);
                        assert_eq!(auth, format!("Bearer {}", on_disk.binding.broker_token));
                        if self.fail_first_maintenance.replace(false) {
                            return Err(HttpError::Unreachable);
                        }
                        Ok(HttpResponse {
                            status: 200,
                            headers: vec![],
                            body: serde_json::to_vec(&serde_json::json!({
                                "access_key_id": "ACCESS",
                                "secret_access_key": "SECRET",
                                "session_token": "SESSION",
                                "endpoint": "https://s3.example.invalid",
                                "expires_at": "1970-01-01T00:02:00Z"
                            }))
                            .unwrap(),
                        })
                    }
                    other => panic!("unexpected scope {other}"),
                }
            }
        }
        let journal = tempfile::tempdir().unwrap();
        let instance_id = seed_committed_identity(journal.path());
        solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
        solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
        let initial = HostedBinding {
            broker_endpoint: "https://broker.example.invalid".into(),
            account_id: "acct-1".into(),
            instance_id: instance_id.clone(),
            bucket: "bucket".into(),
            prefix: "prefix/".into(),
            broker_token: "T1_SECRET".into(),
        };
        save_hosted_binding_with_isolation(journal.path(), &initial, false).unwrap();

        let broker = SequencedBroker {
            journal: journal.path().to_path_buf(),
            instance_id,
            fail_first_maintenance: std::cell::Cell::new(true),
            calls: RefCell::new(vec![]),
        };
        let clock = TestClock;
        let maintenance = Maintenance;
        let empty_runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        // Crash between save (T2) and activation (maintenance unreachable): zero restic calls,
        // KeysLeft::Unchanged, T2 kept on disk (0o600), and no secrets leaked in error/config.
        let first = rotate_recovery_key(
            journal.path(),
            &BackupServices {
                runner: &empty_runner,
                http: &broker,
                clock: &clock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: None,
                version: "test",
                journal_maintenance: &maintenance,
            },
        );
        assert_eq!(first.status, "error");
        assert_eq!(first.reason_code.as_deref(), Some("broker_unreachable"));
        assert_eq!(first.keys, Some(KeysLeft::Unchanged));
        assert!(empty_runner.commands.borrow().is_empty());
        assert!(!first.error_text.as_deref().unwrap_or("").contains("SECRET"));
        let config_bytes =
            std::fs::read_to_string(journal.path().join("config/journal.json")).unwrap();
        assert!(!config_bytes.contains("T1_SECRET"));
        assert!(!config_bytes.contains("T2_SECRET"));
        assert_eq!(
            load_hosted_binding_stored(journal.path())
                .unwrap()
                .binding
                .broker_token,
            "T2_SECRET"
        );
        #[cfg(unix)]
        assert_eq!(
            std::os::unix::fs::MetadataExt::mode(
                &std::fs::metadata(journal.path().join("backup/hosted/binding.json")).unwrap()
            ) & 0o777,
            0o600
        );

        // Retry sends rotate-token with Bearer T2_SECRET -> T3_SECRET -> maintenance(T3_SECRET) -> ok.
        let second_runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, r#"[{"id":"old","current":true}]"#),
                output(0, ""),
                output(0, ""),
                output(0, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        let second = rotate_recovery_key(
            journal.path(),
            &BackupServices {
                runner: &second_runner,
                http: &broker,
                clock: &clock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: None,
                version: "test",
                journal_maintenance: &maintenance,
            },
        );
        assert_eq!(second.status, "ok");
        assert_eq!(
            load_hosted_binding_stored(journal.path())
                .unwrap()
                .binding
                .broker_token,
            "T3_SECRET"
        );
        assert_eq!(
            *broker.calls.borrow(),
            vec![
                ("rotate-token".into(), "Bearer T1_SECRET".into()),
                ("maintenance".into(), "Bearer T2_SECRET".into()),
                ("rotate-token".into(), "Bearer T2_SECRET".into()),
                ("maintenance".into(), "Bearer T3_SECRET".into()),
            ]
        );

        // A later replacement on hosted storage must swap the pass even
        // when a prior change left another repository behind.
        let path = journal.path();
        solstone_core_backup::set_enabled(path, true).unwrap();
        let file = path.join("config/journal.json");
        let mut doc: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let abandoned = "a".repeat(64);
        doc["backup"]["deferred_key_revocation"] = serde_json::json!({
            "original_key_id":abandoned, "candidate_binding":"b".repeat(64),
            "setup_fingerprint":"c".repeat(64),
            "execution":{"mode":"byo","backend":"s3","repository":"s3:gone/old","credential_binding":"d".repeat(64)}
        });
        std::fs::write(file, serde_json::to_vec(&doc).unwrap()).unwrap();
        let backup = solstone_core_backup::get_backup_config(path).unwrap();
        let current = load_hosted_binding_stored(path).unwrap();
        let question = |binding: &HostedBinding| {
            solstone_core_backup::left_behind_question(&backup, Some(binding))
                .unwrap()
                .0
        };
        let inventory = |daily: bool| {
            output(
                0,
                &serde_json::json!([
                    {"id":"e".repeat(64),"current":daily},
                    {"id":"f".repeat(64),"current":!daily}
                ])
                .to_string(),
            )
        };
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                inventory(true),
                inventory(false),
                inventory(false),
                output(0, ""),
                output(0, ""),
                output(0, ""),
            ])),
            commands: RefCell::new(vec![]),
        };
        let tools = services(&runner, &broker, &clock, &maintenance);
        let rotate = |binding: &HostedBinding| {
            crate::rotation::rotate_with_answer(path, &tools, Some(&question(binding)))
        };
        broker.calls.borrow_mut().clear();
        assert_eq!(
            rotate(&initial).reason_code.as_deref(),
            Some("backup_setup_changed")
        );
        assert!(broker.calls.borrow().is_empty());
        let finished = rotate(&current.binding);
        assert_eq!(finished.status, "ok", "{finished:?}");
        assert_eq!(
            *broker.calls.borrow(),
            vec![
                ("rotate-token".into(), "Bearer T3_SECRET".into()),
                ("maintenance".into(), "Bearer T4_SECRET".into())
            ]
        );
        let after = solstone_core_backup::get_backup_config(path).unwrap();
        assert_eq!(after["left_behind_key_ids"][0], abandoned);
        assert!(after.get("deferred_key_revocation").is_none());
    }

    #[test]
    fn fresh_operated_rotation_fails_closed_on_rotate_token_errors_and_preserves_settings() {
        use solstone_core_backup::{HostedBinding, load_hosted_binding, save_hosted_binding};
        struct FixedHttp(Result<HttpResponse, HttpError>);
        impl HttpTransport for FixedHttp {
            fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
                self.0.clone()
            }
        }
        for (response, expected_reason) in [
            (
                Ok(HttpResponse {
                    status: 401,
                    headers: vec![],
                    body: br#"{"error":"invalid_token"}"#.to_vec(),
                }),
                "binding_invalid",
            ),
            (
                Ok(HttpResponse {
                    status: 400,
                    headers: vec![],
                    body: br#"{"error":"invalid_scope"}"#.to_vec(),
                }),
                "broker_error",
            ),
            (
                Ok(HttpResponse {
                    status: 403,
                    headers: vec![],
                    body: br#"{"error":"journal_proof_required"}"#.to_vec(),
                }),
                "broker_error",
            ),
            (Err(HttpError::Timeout), "broker_unreachable"),
        ] {
            let journal = tempfile::tempdir().unwrap();
            let instance_id = seed_committed_identity(journal.path());
            solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
            solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
            let binding = HostedBinding {
                broker_endpoint: "https://broker.example.invalid".into(),
                account_id: "acct".into(),
                instance_id,
                bucket: "bucket".into(),
                prefix: "prefix/".into(),
                broker_token: "T1".into(),
            };
            save_hosted_binding(journal.path(), &binding).unwrap();
            let before_cfg = std::fs::read(journal.path().join("config/journal.json")).unwrap();
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let http = FixedHttp(response);
            let result = rotate_recovery_key(
                journal.path(),
                &BackupServices {
                    runner: &runner,
                    http: &http,
                    clock: &TestClock,
                    restic: Some((Path::new("/fixture/bin/restic")).into()),
                    rclone_path: None,
                    version: "test",
                    journal_maintenance: &Maintenance,
                },
            );
            assert_eq!(result.status, "error");
            assert_eq!(result.reason_code.as_deref(), Some(expected_reason));
            assert_eq!(result.keys, Some(KeysLeft::Unchanged));
            assert!(runner.commands.borrow().is_empty());
            assert_eq!(
                std::fs::read(journal.path().join("config/journal.json")).unwrap(),
                before_cfg
            );
            assert_eq!(load_hosted_binding(journal.path()), Some(binding));
        }
    }

    #[test]
    fn resumed_pre_upgrade_rotation_rotates_and_confirms_only_after_clear_intent() {
        use solstone_core_backup::{
            HostedBinding, load_hosted_binding_stored, save_hosted_binding_with_isolation,
        };
        for (early_absent, fail_confirm) in [(false, false), (true, false), (false, true)] {
            let journal = tempfile::tempdir().unwrap();
            let instance_id = seed_committed_identity(journal.path());
            solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
            solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
            let legacy = HostedBinding {
                broker_endpoint: "https://broker.example.invalid".into(),
                account_id: "acct".into(),
                instance_id,
                bucket: "bucket".into(),
                prefix: "prefix/".into(),
                broker_token: "T_LEGACY".into(),
            };
            save_hosted_binding_with_isolation(journal.path(), &legacy, false).unwrap();
            let keys = solstone_core_backup::get_keys(journal.path())
                .unwrap()
                .unwrap();
            let setup = solstone_core_backup::backup_setup_fingerprint(
                &solstone_core_backup::get_backup_config(journal.path()).unwrap(),
                Some(&legacy),
            )
            .unwrap();
            let pending = PendingKeyRevocation {
                original_key_id: "old_key".into(),
                candidate_binding: solstone_core_backup::candidate_binding(
                    &keys.daily_key,
                    &keys.recovery_key,
                )
                .unwrap(),
                execution: PendingExecution {
                    mode: "operated".into(),
                    repository: "s3:https://s3.example.invalid/bucket/prefix/".into(),
                    backend: "s3".into(),
                    credential_binding: setup.clone(),
                },
                setup_fingerprint: Some(setup),
            };
            let config_path = journal.path().join("config/journal.json");
            let mut cfg: Value =
                serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
            cfg["backup"]["pending_key_revocation"] = serde_json::to_value(&pending).unwrap();
            std::fs::write(&config_path, serde_json::to_vec(&cfg).unwrap()).unwrap();

            struct ResumeBroker {
                journal: std::path::PathBuf,
                fail_confirm: bool,
                calls: RefCell<Vec<(String, String)>>,
            }
            impl HttpTransport for ResumeBroker {
                fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
                    let auth = request
                        .headers
                        .iter()
                        .find(|(k, _)| k == "Authorization")
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default();
                    let body: Value = serde_json::from_slice(&request.body).unwrap();
                    let scope = body["scope"].as_str().unwrap().to_owned();
                    self.calls.borrow_mut().push((scope.clone(), auth.clone()));
                    match scope.as_str() {
                        "maintenance" => {
                            // Must still carry pending_key_revocation and use legacy token.
                            assert!(
                                solstone_core_backup::get_backup_config(&self.journal)
                                    .unwrap()
                                    .contains_key("pending_key_revocation")
                            );
                            assert_eq!(auth, "Bearer T_LEGACY");
                            Ok(HttpResponse {
                                status: 200,
                                headers: vec![],
                                body: serde_json::to_vec(&serde_json::json!({
                                    "access_key_id": "ACCESS",
                                    "secret_access_key": "SECRET",
                                    "session_token": "SESSION",
                                    "endpoint": "https://s3.example.invalid",
                                    "expires_at": "1970-01-01T00:02:00Z"
                                }))
                                .unwrap(),
                            })
                        }
                        "rotate-token" => {
                            // Must run strictly AFTER pending_key_revocation was cleared.
                            assert!(
                                !solstone_core_backup::get_backup_config(&self.journal)
                                    .unwrap()
                                    .contains_key("pending_key_revocation")
                            );
                            assert_eq!(auth, "Bearer T_LEGACY");
                            Ok(HttpResponse {
                                status: 200,
                                headers: vec![],
                                body: serde_json::to_vec(&serde_json::json!({
                                    "broker_token": "T_FRESH"
                                }))
                                .unwrap(),
                            })
                        }
                        "rotate-confirm" => {
                            assert_eq!(auth, "Bearer T_FRESH");
                            if self.fail_confirm {
                                return Err(HttpError::Timeout);
                            }
                            Ok(HttpResponse {
                                status: 200,
                                headers: vec![],
                                body: br#"{"confirmed":true}"#.to_vec(),
                            })
                        }
                        other => panic!("unexpected scope {other}"),
                    }
                }
            }
            let broker = ResumeBroker {
                journal: journal.path().to_path_buf(),
                fail_confirm,
                calls: RefCell::new(vec![]),
            };
            let outputs = if early_absent {
                VecDeque::from([
                    output(0, ""),
                    output(0, r#"[{"id":"daily","current":true}]"#),
                ])
            } else {
                VecDeque::from([
                    output(0, ""),
                    output(
                        0,
                        r#"[{"id":"old_key","current":false},{"id":"daily","current":true}]"#,
                    ),
                    output(0, ""),
                ])
            };
            let runner = Script {
                outputs: RefCell::new(outputs),
                commands: RefCell::new(vec![]),
            };
            let result = rotate_recovery_key(
                journal.path(),
                &BackupServices {
                    runner: &runner,
                    http: &broker,
                    clock: &TestClock,
                    restic: Some((Path::new("/fixture/bin/restic")).into()),
                    rclone_path: None,
                    version: "test",
                    journal_maintenance: &Maintenance,
                },
            );
            if fail_confirm {
                assert_eq!(result.status, "error");
                assert_eq!(result.reason_code.as_deref(), Some("broker_unreachable"));
                assert_eq!(result.keys, Some(KeysLeft::Replaced));
            } else {
                assert_eq!(result.status, "ok");
            }
            let stored = load_hosted_binding_stored(journal.path()).unwrap();
            assert_eq!(stored.binding.broker_token, "T_FRESH");
            assert!(stored.excluded_from_backup);
            assert_eq!(
                *broker.calls.borrow(),
                vec![
                    ("maintenance".into(), "Bearer T_LEGACY".into()),
                    ("rotate-token".into(), "Bearer T_LEGACY".into()),
                    ("rotate-confirm".into(), "Bearer T_FRESH".into()),
                ]
            );
        }

        // Concurrent swap while finish_resumed_pass_rotation waits on pass-rotation.lock:
        // skips rotate-token and still confirms the swapped token before reporting ok.
        let journal = tempfile::tempdir().unwrap();
        let instance_id = seed_committed_identity(journal.path());
        solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
        solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
        let legacy = HostedBinding {
            broker_endpoint: "https://broker.example.invalid".into(),
            account_id: "acct-resume-concurrent".into(),
            instance_id,
            bucket: "bucket".into(),
            prefix: "prefix/".into(),
            broker_token: "T_LEGACY".into(),
        };
        save_hosted_binding_with_isolation(journal.path(), &legacy, false).unwrap();
        let cfg_map = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        let setup = backup_setup_fingerprint(&cfg_map, Some(&legacy)).unwrap();
        let daily_key = cfg_map["daily_key"].as_str().unwrap().to_owned();
        let recovery_key = cfg_map["recovery_key"].as_str().unwrap().to_owned();
        let pending = PendingKeyRevocation {
            original_key_id: "old_key".into(),
            candidate_binding: candidate_binding(&daily_key, &recovery_key).unwrap(),
            execution: PendingExecution {
                mode: "operated".into(),
                repository: "s3:https://s3.example.invalid/bucket/prefix/".into(),
                backend: "s3".into(),
                credential_binding: setup.clone(),
            },
            setup_fingerprint: Some(setup),
        };
        let config_path = journal.path().join("config/journal.json");
        let mut cfg: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        cfg["backup"]["pending_key_revocation"] = serde_json::to_value(&pending).unwrap();
        std::fs::write(&config_path, serde_json::to_vec(&cfg).unwrap()).unwrap();

        struct ConcurrentConfirmBroker {
            calls: std::sync::Mutex<Vec<(String, String)>>,
        }
        impl HttpTransport for ConcurrentConfirmBroker {
            fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
                let auth = request
                    .headers
                    .iter()
                    .find(|(k, _)| k == "Authorization")
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default();
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                let scope = body["scope"].as_str().unwrap().to_owned();
                self.calls
                    .lock()
                    .unwrap()
                    .push((scope.clone(), auth.clone()));
                match scope.as_str() {
                    "maintenance" => {
                        assert_eq!(auth, "Bearer T_LEGACY");
                        Ok(HttpResponse {
                            status: 200,
                            headers: vec![],
                            body: serde_json::to_vec(&serde_json::json!({
                                "access_key_id": "ACCESS",
                                "secret_access_key": "SECRET",
                                "session_token": "SESSION",
                                "endpoint": "https://s3.example.invalid",
                                "expires_at": "1970-01-01T00:02:00Z"
                            }))
                            .unwrap(),
                        })
                    }
                    "rotate-confirm" => {
                        assert_eq!(auth, "Bearer T_CONCURRENT");
                        Ok(HttpResponse {
                            status: 200,
                            headers: vec![],
                            body: br#"{"confirmed":true}"#.to_vec(),
                        })
                    }
                    other => panic!("unexpected scope {other}"),
                }
            }
        }
        let held = hold_pass_rotation_lock(journal.path(), None).unwrap();
        let broker = Arc::new(ConcurrentConfirmBroker {
            calls: std::sync::Mutex::new(vec![]),
        });
        let worker_path = journal.path().to_path_buf();
        let worker_broker = Arc::clone(&broker);
        let handle = std::thread::spawn(move || {
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, ""),
                    output(0, r#"[{"id":"daily","current":true}]"#),
                ])),
                commands: RefCell::new(vec![]),
            };
            rotate_recovery_key(
                &worker_path,
                &BackupServices {
                    runner: &runner,
                    http: worker_broker.as_ref(),
                    clock: &TestClock,
                    restic: Some((Path::new("/fixture/bin/restic")).into()),
                    rclone_path: None,
                    version: "test",
                    journal_maintenance: &Maintenance,
                },
            )
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while solstone_core_backup::get_backup_config(journal.path())
            .map(|c| c.contains_key("pending_key_revocation"))
            .unwrap_or(true)
        {
            assert!(
                Instant::now() < deadline,
                "timed out waiting for clear_intent"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let swapped = HostedBinding {
            broker_token: "T_CONCURRENT".into(),
            ..legacy
        };
        save_hosted_binding_with_isolation(journal.path(), &swapped, true).unwrap();
        drop(held);
        let res = handle.join().unwrap();
        assert_eq!(res.status, "ok", "{res:?}");
        assert_eq!(
            *broker.calls.lock().unwrap(),
            vec![
                ("maintenance".into(), "Bearer T_LEGACY".into()),
                ("rotate-confirm".into(), "Bearer T_CONCURRENT".into()),
            ]
        );
    }

    #[test]
    fn fresh_operated_rotation_handles_409_500_identity_errors_and_cas_change_without_restic() {
        use solstone_core_backup::{
            HostedBinding, load_hosted_binding_stored, save_hosted_binding_with_isolation,
        };
        struct StatusBroker {
            status: u16,
            body: &'static [u8],
            calls: std::cell::Cell<usize>,
        }
        impl HttpTransport for StatusBroker {
            fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
                self.calls.set(self.calls.get() + 1);
                Ok(HttpResponse {
                    status: self.status,
                    headers: vec![],
                    body: self.body.to_vec(),
                })
            }
        }
        fn make_services<'a>(
            runner: &'a Script,
            http: &'a dyn HttpTransport,
        ) -> BackupServices<'a> {
            BackupServices {
                runner,
                http,
                clock: &TestClock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: None,
                version: "test",
                journal_maintenance: &Maintenance,
            }
        }

        // 409 deletion_in_progress and 500 broker_error both map to broker_error: zero restic calls, KeysLeft::Unchanged.
        for (status, body, expected_reason) in [
            (
                409,
                br#"{"error":"deletion_in_progress"}"#.as_slice(),
                "broker_error",
            ),
            (
                500,
                br#"{"error":"internal_error"}"#.as_slice(),
                "broker_error",
            ),
        ] {
            let journal = tempfile::tempdir().unwrap();
            let instance_id = seed_committed_identity(journal.path());
            solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
            solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
            let initial = HostedBinding {
                broker_endpoint: "https://broker.example.invalid".into(),
                account_id: "acct-err".into(),
                instance_id,
                bucket: "bucket".into(),
                prefix: "prefix/".into(),
                broker_token: "T_ERR".into(),
            };
            save_hosted_binding_with_isolation(journal.path(), &initial, true).unwrap();
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let broker = StatusBroker {
                status,
                body,
                calls: std::cell::Cell::new(0),
            };
            let res = rotate_recovery_key(journal.path(), &make_services(&runner, &broker));
            assert_eq!(res.status, "error");
            assert_eq!(res.reason_code.as_deref(), Some(expected_reason));
            assert_eq!(res.keys, Some(KeysLeft::Unchanged));
            assert!(runner.commands.borrow().is_empty());
            assert_eq!(
                load_hosted_binding_stored(journal.path())
                    .unwrap()
                    .binding
                    .broker_token,
                "T_ERR"
            );
        }

        // Missing link/ca -> failed; mismatched link/ca -> binding_invalid; zero broker/restic calls.
        for (seed_ca, expected_reason) in [(false, "failed"), (true, "binding_invalid")] {
            let journal = tempfile::tempdir().unwrap();
            if seed_ca {
                let _ = seed_committed_identity(journal.path());
            }
            solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
            solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
            let initial = HostedBinding {
                broker_endpoint: "https://broker.example.invalid".into(),
                account_id: "acct-id".into(),
                instance_id: "00000000-0000-0000-0000-000000000000".into(),
                bucket: "bucket".into(),
                prefix: "prefix/".into(),
                broker_token: "T_ID".into(),
            };
            save_hosted_binding_with_isolation(journal.path(), &initial, true).unwrap();
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let broker = StatusBroker {
                status: 500,
                body: b"{}",
                calls: std::cell::Cell::new(0),
            };
            let res = rotate_recovery_key(journal.path(), &make_services(&runner, &broker));
            assert_eq!(res.status, "error");
            assert_eq!(res.reason_code.as_deref(), Some(expected_reason));
            assert_eq!(res.keys, Some(KeysLeft::Unchanged));
            assert_eq!(broker.calls.get(), 0);
            assert!(runner.commands.borrow().is_empty());
        }

        // CAS BindingChanged: portal reconnect swaps binding.json while rotate-token is in flight.
        struct SwappingBroker {
            journal: std::path::PathBuf,
            replacement: HostedBinding,
        }
        impl HttpTransport for SwappingBroker {
            fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
                save_hosted_binding_with_isolation(&self.journal, &self.replacement, true).unwrap();
                Ok(HttpResponse {
                    status: 200,
                    headers: vec![],
                    body: br#"{"broker_token":"T_STALE_ROTATED"}"#.to_vec(),
                })
            }
        }
        let journal = tempfile::tempdir().unwrap();
        let instance_id = seed_committed_identity(journal.path());
        solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
        solstone_core_backup::generate_and_store_keys(journal.path()).unwrap();
        let initial = HostedBinding {
            broker_endpoint: "https://broker.example.invalid".into(),
            account_id: "acct-cas".into(),
            instance_id: instance_id.clone(),
            bucket: "bucket".into(),
            prefix: "prefix/".into(),
            broker_token: "T_OLD".into(),
        };
        let reconnected = HostedBinding {
            broker_token: "T_RECONNECTED".into(),
            ..initial.clone()
        };
        save_hosted_binding_with_isolation(journal.path(), &initial, true).unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let broker = SwappingBroker {
            journal: journal.path().to_path_buf(),
            replacement: reconnected,
        };
        let res = rotate_recovery_key(journal.path(), &make_services(&runner, &broker));
        assert_eq!(res.status, "error");
        assert_eq!(res.reason_code.as_deref(), Some("failed"));
        assert_eq!(res.keys, Some(KeysLeft::Unchanged));
        assert!(runner.commands.borrow().is_empty());
        assert_eq!(
            load_hosted_binding_stored(journal.path())
                .unwrap()
                .binding
                .broker_token,
            "T_RECONNECTED"
        );
    }
}
