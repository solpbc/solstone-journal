// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::BackupError;
use solstone_core_journal_config::ConfigLoadError;
use solstone_core_journal_config_write::ConfigMutationError;
use solstone_core_journal_io::errors::{AtomicWriteError, LockError};
use std::io;

/// What went wrong with the settings file, for the owner to read. Never what the
/// parser said, which can quote what the file holds.
pub fn settings_error(error: &BackupError) -> String {
    match error {
        BackupError::ConfigLoad(error) => unread(error),
        BackupError::ConfigMutation(error) => unsaved(error),
        _ => "the backup settings weren't read or saved".to_owned(),
    }
}

fn unread(error: &ConfigLoadError) -> String {
    let ConfigLoadError::Corrupt { source, .. } = error;
    match source.downcast_ref::<io::Error>() {
        Some(error) => format!("the settings file wasn't read: {}", error.kind()),
        None => "the settings file isn't valid".to_owned(),
    }
}

fn unsaved(error: &ConfigMutationError) -> String {
    let kind = match error {
        ConfigMutationError::Load(error) => return unread(error),
        ConfigMutationError::Lock(LockError::Timeout(_)) => io::ErrorKind::TimedOut,
        ConfigMutationError::Lock(LockError::Io { source, .. })
        | ConfigMutationError::Write(AtomicWriteError::Io { source, .. }) => source.kind(),
        #[cfg(windows)]
        ConfigMutationError::Write(AtomicWriteError::PublicationUncertain { source, .. }) => {
            source.kind()
        }
    };
    format!("the settings file wasn't saved: {kind}")
}
