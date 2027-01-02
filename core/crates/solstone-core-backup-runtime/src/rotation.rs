// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Recovery-key rotation with platform-specific publication contracts.

use std::fmt;
use std::path::Path;

use crate::engine::BackupServices;

pub const ROTATION_TIMEOUT_SECONDS: u64 = 5 * 60;

#[derive(Clone, PartialEq, Eq)]
pub struct RotationResult {
    pub status: String,
    pub reason_code: Option<String>,
    pub recovery_key: Option<String>,
    pub recovery_key_display: Option<String>,
    /// For the owner to open: the step that failed and the kind of error, or what
    /// restic said, already through its cleaner.
    pub error_text: Option<String>,
    /// With an error: which key the owner needs now. Nothing when the settings
    /// couldn't be read.
    pub keys: Option<KeysLeft>,
}

/// The recovery keys after a change that didn't finish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeysLeft {
    /// The one from before this try is still the journal's.
    Unchanged,
    /// A new one is saved, and the old one may still open the backup.
    Changing,
    /// A new one is saved, and the old one is out of the backup.
    Replaced,
}

impl KeysLeft {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unchanged => "recovery_key_unchanged",
            Self::Changing => "recovery_key_changing",
            Self::Replaced => "recovery_key_replaced",
        }
    }

    /// For a change that never started.
    pub fn untouched(journal: &Path) -> Option<Self> {
        SavedKey::read(journal).map(|saved| saved.left(&saved))
    }
}

#[derive(PartialEq, Eq)]
struct SavedKey {
    recovery_key: Option<String>,
    changing: bool,
}

impl SavedKey {
    fn read(journal: &Path) -> Option<Self> {
        let backup = solstone_core_backup::get_backup_config(journal).ok()?;
        Some(Self {
            recovery_key: backup
                .get("recovery_key")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            changing: backup.contains_key("pending_key_revocation"),
        })
    }

    /// The note of a change goes away only once the old key is out of the backup,
    /// so a missing one doesn't mean that nothing changed.
    fn left(&self, after: &Self) -> KeysLeft {
        if after.changing {
            KeysLeft::Changing
        } else if self == after {
            KeysLeft::Unchanged
        } else {
            KeysLeft::Replaced
        }
    }
}

impl fmt::Debug for RotationResult {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RotationResult")
            .field("status", &self.status)
            .field("reason_code", &self.reason_code)
            .field(
                "recovery_key",
                &self.recovery_key.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "recovery_key_display",
                &self.recovery_key_display.as_ref().map(|_| "<redacted>"),
            )
            .field("error_text", &self.error_text)
            .field("keys", &self.keys)
            .finish()
    }
}

fn error(reason: impl Into<String>) -> RotationResult {
    RotationResult {
        status: "error".into(),
        reason_code: Some(reason.into()),
        recovery_key: None,
        recovery_key_display: None,
        error_text: None,
        keys: None,
    }
}

impl RotationResult {
    /// Nothing to change: backup isn't set up here.
    fn skipped() -> Self {
        Self {
            status: "skipped".into(),
            reason_code: None,
            ..error("")
        }
    }

    fn said(mut self, text: impl Into<String>) -> Self {
        self.error_text = Some(text.into());
        self
    }
}

/// A step of this journal's own that failed, by name and never by its error's
/// text, which can hold what a file says.
fn stopped(step: &str) -> RotationResult {
    error("failed").said(step)
}

/// A key change under way is tied to the storage and credentials it began with,
/// so no later try can finish it once those are others.
fn setup_changed() -> RotationResult {
    error("backup_setup_changed").said("the backup's setup changed since an earlier try")
}

/// The new key was added and then didn't open the backup. That isn't this
/// journal's own key, which is what `auth_failed` means.
fn new_key_refused(found: crate::destination::DestinationStatus) -> RotationResult {
    if found.reason_code == "auth_failed" {
        return RotationResult {
            error_text: found.error_text,
            ..stopped("the new key doesn't open the backup")
        };
    }
    map_error(
        crate::repo::RepoError::Unusable(found),
        "checking the new key",
    )
}

/// `step` is for an error that came without any words of its own.
fn map_error(repo_error: crate::repo::RepoError, step: &str) -> RotationResult {
    match repo_error {
        crate::repo::RepoError::Key(key) => RotationResult {
            error_text: key.error_text.clone().or_else(|| Some(step.into())),
            ..error(key.reason_code)
        },
        #[cfg(target_os = "ios")]
        crate::repo::RepoError::Callable(failure) => {
            let reason = match failure.diagnostic.as_str() {
                "AUTH_FAILED" => "auth_failed",
                "REPO_MISSING" => "repo_missing",
                "REPO_LOCKED" => "locked",
                "CANCELLED" if failure.deadline_requested => "timeout",
                _ => "failed",
            };
            error(reason).said(step)
        }
        // Credentials the storage refused have their own code there already.
        crate::repo::RepoError::Unusable(found) => RotationResult {
            error_text: found.error_text,
            ..error(found.reason_code)
        },
        other => RotationResult {
            error_text: other
                .error_text()
                .map(str::to_owned)
                .or_else(|| Some(step.into())),
            ..error("failed")
        },
    }
}

#[cfg(feature = "test-hooks")]
static REMOVAL_PAUSE_HOOK: std::sync::Mutex<
    Option<(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>)>,
> = std::sync::Mutex::new(None);

#[cfg(feature = "test-hooks")]
pub fn arm_rotation_pause() -> (std::sync::mpsc::Receiver<()>, std::sync::mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    *REMOVAL_PAUSE_HOOK.lock().unwrap() = Some((entered_tx, release_rx));
    (entered_rx, release_tx)
}

#[cfg(feature = "test-hooks")]
pub fn pause_after_remote_removal() {
    let pair = {
        let mut guard = REMOVAL_PAUSE_HOOK.lock().unwrap();
        guard.take()
    };
    if let Some((entered_tx, release_rx)) = pair {
        let _ = entered_tx.send(());
        let _ = release_rx.recv();
    }
}

pub mod resume;
pub(crate) mod transaction;
pub(crate) use transaction::retry_inventory;
#[cfg(all(unix, feature = "test-hooks"))]
pub use transaction::{arm_rotation_parent_sync_fault, rotation_parent_sync_fault_observation};

/// Publish and confirm replacement material before revoking the recorded original.
pub fn rotate_recovery_key(journal: &Path, services: &BackupServices<'_>) -> RotationResult {
    rotate_with_answer(journal, services, None)
}

/// The backup page can carry the owner's answer about unreachable storage.
pub fn rotate_with_answer(
    journal: &Path,
    services: &BackupServices<'_>,
    leave_behind: Option<&str>,
) -> RotationResult {
    let before = SavedKey::read(journal);
    let mut result = transaction::rotate_recovery_key(journal, services, leave_behind);
    if result.status == "error" {
        result.keys = before
            .zip(SavedKey::read(journal))
            .map(|(before, after)| before.left(&after));
    }
    if result.status == "ok" || result.keys == Some(KeysLeft::Replaced) {
        back_up_with_the_new_key(journal);
    }
    result
}

/// The old key opens nothing now, and the new one restores only from a backup
/// that has it. So this doesn't wait for the one on the hour, which still comes
/// if it can't be asked for.
fn back_up_with_the_new_key(journal: &Path) {
    if crate::backup_enabled(journal) && !crate::backup_paused(journal) {
        crate::supervisor::request(journal, "backup:run");
    }
}
