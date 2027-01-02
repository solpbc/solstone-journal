// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fmt;

use serde_json::{Map, Value};
use solstone_core_journal_config::ConfigLoadError;
use solstone_core_journal_config_write::ConfigMutationError;

mod answer;
pub mod archive_activity;
pub mod archive_admission;
pub mod archive_readback;
#[cfg(unix)]
pub mod bounded_child;
mod bundle_secret;
mod check;
mod defaults;
mod destination;
mod exit_reason;
mod hosted;
#[cfg(any(
    target_os = "ios",
    all(
        any(
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "macos", target_arch = "aarch64")
        ),
        feature = "native-archive-host-tests"
    )
))]
#[doc(hidden)]
pub mod ios_native;
#[cfg(any(
    target_os = "ios",
    all(
        any(
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "macos", target_arch = "aarch64")
        ),
        feature = "native-archive-host-tests"
    )
))]
#[doc(hidden)]
pub mod ios_repository;
mod key_test;
mod keys;
pub mod lock_wait;
mod merge;
#[cfg(target_os = "macos")]
pub mod owned_creator;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod owned_dns;
#[cfg(target_os = "macos")]
mod parent_watch;
mod rotation_binding;
mod settings_error;
mod state;
mod step;
pub mod teardown_configuration;
pub mod teardown_recovery;
mod tool_message;
mod turn_off_proof;

pub use answer::{
    BackupAnswer, BackupState, LatestTry, PERSISTENT_BACKUP_REASONS, TrySetup, backup_answer,
};
pub use archive_readback::SUPPORTED_RESTIC_VERSION;
pub use bundle_secret::{
    EarlierSecret, bundle_secret, earlier_bundle_secrets, keep_earlier_bundle_secrets,
    replace_recovery_key, take_over_recovery_key,
};
pub use check::{
    Check, CheckedStorage, SetupInUse, VERIFICATION_INTEGRITY_REASONS,
    VERIFICATION_MAX_AGE_SECONDS, WeeklyCheck, check_offload_reads, check_shown, hosted_storage,
    observed_repository, own_storage, part_to_read_again, read_setup_in_use, recording_storage,
    remember_repository, setup_in_use,
};
pub use defaults::backup_defaults;
pub use destination::{assemble_backend_env, repository_names_backend};
pub use exit_reason::reason_for_returncode;
pub use hosted::{
    HostedBindingSwapOutcome, StoredHostedBinding, delete_hosted_binding, delete_hosted_binding_if,
    hold_pass_rotation_lock, hosted_binding_read_path, load_hosted_binding,
    load_hosted_binding_at_root, load_hosted_binding_stored, load_hosted_binding_stored_at_root,
    replace_hosted_binding_if, save_hosted_binding, save_hosted_binding_with_isolation,
};
pub use key_test::{
    KEY_GROUPS, KeyAnswer, KeyAsk, KeyTest, KeyTestRefusal, adopt_recovery_key, is_recovery_key,
    note_recovery_key_shown, recovery_key_ask, recovery_key_is_shown, recovery_key_test,
    recovery_key_was_typed, try_recovery_key,
};
pub use keys::{
    CROCKFORD_ALPHABET, RECOVERY_KEY_LENGTH, confirm_recovery_key, format_recovery_key_display,
    generate_daily_key, generate_recovery_key, parse_recovery_key,
};
pub use merge::{DamagedSetting, damaged_backup_setting, merge_backup_config};
pub use rotation_binding::{RotationBindingExclusion, hold_rotation_binding_at_root};
pub use settings_error::settings_error;
pub use state::{
    ERROR_TEXT, EarlierOffload, FAILED_ATTEMPTS, FAILING_SINCE, FilesUntold, PendingExecution,
    PendingKeyRevocation, RECOVERY_BINDINGS, RecoveryKeyRefusal, abandoned_key_ids,
    backup_paused_at, backup_set_up, backup_setup_fingerprint, bind_recovery_key_to_bundles,
    candidate_binding, clear_backup_config, clear_backup_config_at_root,
    clear_backup_config_if_unchanged, clear_pending_key_revocation_at_root, credential_binding,
    destination_from_config, destination_identity, destination_in_use, generate_and_store_keys,
    get_backup_config, get_destination, get_keys, journal_recovery_key, left_behind_question,
    offload_marked, operated_setup_fingerprint, prepare_daily_key, rebind_key_revocation_at_root,
    record_backup_attempt, record_backup_result, record_checks, record_earlier_offload,
    record_files_untold, record_offload_result, record_prune_result, record_restore_result,
    record_verification_result, recovery_bindings, recovery_key_is_confirmed,
    replace_recovery_key_at_root, set_backup_paused, set_destination, set_enabled,
    set_first_destination, set_mode, set_mode_at_root_checked, set_offload,
    set_recovery_key_confirmed, set_retention, stage_pending_key_revocation_at_root,
    stage_replacement_at_root, status_view, with_backup_task_checkpoint,
};
pub use step::{Scheduled, Step, WayOut, failing_backup_guide, way_out, way_out_after_try};
pub use teardown_recovery::{TEARDOWN_RECOVERY_VERSION, teardown_recovery_path};
pub use tool_message::{public_setting, shortened, system_error, tool_message, without_a_path};
pub use turn_off_proof::{TURN_OFF_PROOF_FILE, TurnOffProof, forget_turn_off_proof};

pub(crate) const OFFLOAD_STATUSES: [&str; 4] = ["ok", "skipped", "stalled", "error"];
pub(crate) const VERIFICATION_STATUSES: [&str; 3] = ["ok", "skipped", "error"];
pub(crate) const RESTORE_STATUSES: [&str; 5] = ["ok", "no_op", "refused", "degraded", "error"];
pub(crate) const RESTORE_SCOPES: [&str; 3] = ["day", "all", "journal"];

#[derive(Clone, PartialEq, Eq)]
pub struct BackupKeys {
    pub daily_key: String,
    pub recovery_key: String,
}

impl fmt::Debug for BackupKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BackupKeys")
            .field("daily_key", &"<redacted>")
            .field("recovery_key", &"<redacted>")
            .finish()
    }
}

#[derive(Clone, PartialEq)]
pub struct Destination {
    pub repository: String,
    pub backend: String,
    pub credentials: Map<String, Value>,
}

impl fmt::Debug for Destination {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Destination")
            .field("repository", &self.repository)
            .field("backend", &self.backend)
            .field("credentials", &"<redacted>")
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HostedBinding {
    pub broker_endpoint: String,
    pub account_id: String,
    pub instance_id: String,
    pub bucket: String,
    pub prefix: String,
    pub broker_token: String,
}

impl HostedBinding {
    /// A temporary Services grant for reading the selected encrypted backup.
    pub fn is_restore_grant(&self) -> bool {
        self.broker_token.starts_with("restore1.")
    }
}

impl fmt::Debug for HostedBinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HostedBinding")
            .field("broker_endpoint", &self.broker_endpoint)
            .field("account_id", &self.account_id)
            .field("instance_id", &self.instance_id)
            .field("bucket", &self.bucket)
            .field("prefix", &self.prefix)
            .field("broker_token", &"<redacted>")
            .finish()
    }
}

#[derive(Debug)]
pub enum BackupError {
    ConfigLoad(ConfigLoadError),
    ConfigMutation(ConfigMutationError),
    Entropy,
    HostedWrite,
    HostedDelete,
    HostedRead,
    TeardownRecoveryWrite,
    TeardownRecoveryDelete,
    TeardownRecoveryRead,
    TeardownRecoveryCorrupt,
    InvalidMode,
    InvalidRetentionShape,
    InvalidRetentionValue,
    InvalidOffloadShape,
    InvalidOffloadEnabled,
    InvalidOffloadBytes,
    InvalidOffloadStatus,
    InvalidVerificationStatus,
    InvalidRestoreStatus,
    InvalidRestoreScope,
    InvalidRestoreCounters,
    InvalidDestinationShape,
    StoredKeys,
    CanonicalRecoveryLength,
    CanonicalRecoveryCharacters,
    RecoveryParse,
    MissingCredential(&'static str),
    UnsupportedBackend(String),
}

impl fmt::Display for BackupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigLoad(error) => error.fmt(formatter),
            Self::ConfigMutation(error) => error.fmt(formatter),
            Self::Entropy => formatter.write_str("could not generate backup key."),
            Self::HostedWrite => {
                formatter.write_str("could not save the details of your encrypted backup.")
            }
            Self::HostedDelete => {
                formatter.write_str("could not delete the saved details of your encrypted backup.")
            }
            Self::HostedRead => {
                formatter.write_str("could not read the saved details of your encrypted backup.")
            }
            Self::TeardownRecoveryWrite => formatter
                .write_str("could not save the record of turning off and deleting your backup."),
            Self::TeardownRecoveryDelete => formatter
                .write_str("could not delete the record of turning off and deleting your backup."),
            Self::TeardownRecoveryRead => formatter
                .write_str("could not read the record of turning off and deleting your backup."),
            Self::TeardownRecoveryCorrupt => formatter.write_str(
                "the record of turning off and deleting your backup is damaged or invalid.",
            ),
            Self::InvalidMode => formatter.write_str("backup mode must be byo or operated"),
            Self::InvalidRetentionShape => {
                formatter.write_str("backup retention must include hourly, daily, weekly, monthly")
            }
            Self::InvalidRetentionValue => {
                formatter.write_str("backup retention values must be non-negative integers")
            }
            Self::InvalidOffloadShape => formatter
                .write_str("backup offload must include enabled, budget_bytes, floor_bytes"),
            Self::InvalidOffloadEnabled => {
                formatter.write_str("backup offload enabled must be a boolean")
            }
            Self::InvalidOffloadBytes => {
                formatter.write_str("backup offload byte values must be positive integers or null")
            }
            Self::InvalidOffloadStatus => write_closed_vocabulary(
                formatter,
                "backup offload status must be ",
                &OFFLOAD_STATUSES,
            ),
            Self::InvalidVerificationStatus => write_closed_vocabulary(
                formatter,
                "backup verification status must be ",
                &VERIFICATION_STATUSES,
            ),
            Self::InvalidRestoreStatus => write_closed_vocabulary(
                formatter,
                "backup restore status must be ",
                &RESTORE_STATUSES,
            ),
            Self::InvalidRestoreScope => {
                write_closed_vocabulary(formatter, "backup restore scope must be ", &RESTORE_SCOPES)
            }
            Self::InvalidRestoreCounters => {
                formatter.write_str("backup restore counters must be non-negative integers")
            }
            Self::InvalidDestinationShape => {
                formatter.write_str("backup destination must be a JSON object")
            }
            Self::StoredKeys => formatter.write_str("backup keys must be strings when present"),
            Self::CanonicalRecoveryLength => {
                formatter.write_str("canonical recovery key must be exactly 64 characters")
            }
            Self::CanonicalRecoveryCharacters => {
                formatter.write_str("canonical recovery key contains invalid Crockford characters")
            }
            Self::RecoveryParse => formatter.write_str(
                "recovery key must contain exactly 64 Crockford characters after cleanup",
            ),
            Self::MissingCredential(key) => write!(formatter, "missing backup credential: {key}"),
            Self::UnsupportedBackend(_) => formatter.write_str("unsupported backup backend"),
        }
    }
}

impl std::error::Error for BackupError {}

fn write_closed_vocabulary(
    formatter: &mut fmt::Formatter<'_>,
    prefix: &str,
    values: &[&str],
) -> fmt::Result {
    formatter.write_str(prefix)?;
    match values {
        [] => Ok(()),
        [value] => formatter.write_str(value),
        [first, second] => write!(formatter, "{first} or {second}"),
        _ => {
            for value in &values[..values.len() - 1] {
                write!(formatter, "{value}, ")?;
            }
            write!(formatter, "or {}", values[values.len() - 1])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn debug_redacts_secret_bearing_fields() {
        let keys = BackupKeys {
            daily_key: "DAILY_SECRET".into(),
            recovery_key: "RECOVERY_SECRET".into(),
        };
        let destination = Destination {
            repository: "repo".into(),
            backend: "s3".into(),
            credentials: serde_json::from_value(json!({"token": "CREDENTIAL_SECRET"})).unwrap(),
        };
        let binding = HostedBinding {
            broker_endpoint: "endpoint".into(),
            account_id: "account".into(),
            instance_id: "instance".into(),
            bucket: "bucket".into(),
            prefix: "prefix".into(),
            broker_token: "BROKER_TOKEN_SECRET".into(),
        };

        let rendered = format!("{keys:?}\n{destination:?}\n{binding:?}");
        for secret in [
            "DAILY_SECRET",
            "RECOVERY_SECRET",
            "CREDENTIAL_SECRET",
            "BROKER_TOKEN_SECRET",
        ] {
            assert!(!rendered.contains(secret));
        }
    }
}
