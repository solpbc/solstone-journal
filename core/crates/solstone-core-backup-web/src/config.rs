// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value};
use solstone_core_backup::{
    BackupError, damaged_backup_setting, merge_backup_config, settings_error,
};
use solstone_core_journal_config::read_journal_config;
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, mutate_journal_config,
};
use std::path::Path;

/// The settings a call of the backup crate had to read or save.
pub(crate) fn saved<T>(outcome: Result<T, BackupError>) -> Result<T, String> {
    outcome.map_err(|error| settings_error(&error))
}

pub fn backup(root: &Path) -> Result<Map<String, Value>, String> {
    let config = read_journal_config(root)
        .map_err(|error| settings_error(&BackupError::ConfigLoad(error)))?
        .config
        .unwrap_or_default();
    backup_from_map(&config)
}

pub(crate) fn backup_from_map(config: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    // Defaults fill absent configuration, not malformed observations.
    match damaged_backup_setting(config) {
        None => Ok(merge_backup_config(config)),
        Some(setting) => Err(format!("a backup setting isn't valid: {setting:?}")),
    }
}
pub fn mutate<T>(
    root: &Path,
    mutator: impl FnOnce(&mut Map<String, Value>) -> (bool, T),
) -> Result<T, String> {
    mutate_journal_config(root, LockOptions::default(), |config| {
        let backup = config
            .entry("backup".to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        if !backup.is_object() {
            *backup = Value::Object(Map::new());
        }
        let backup = backup
            .as_object_mut()
            .expect("backup was normalized to an object");
        let (changed, value) = mutator(backup);
        JournalConfigMutation { changed, value }
    })
    .map(|result| result.value)
    .map_err(|error| settings_error(&BackupError::ConfigMutation(error)))
}
