// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value};
use solstone_core_backup::{damaged_backup_setting, merge_backup_config};
use solstone_core_journal_config::read_journal_config;
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, mutate_journal_config,
};
use std::path::Path;

pub fn backup(root: &Path) -> Result<Map<String, Value>, ()> {
    let config = read_journal_config(root)
        .map_err(|_| ())?
        .config
        .unwrap_or_default();
    backup_from_map(&config)
}

pub(crate) fn backup_from_map(config: &Map<String, Value>) -> Result<Map<String, Value>, ()> {
    // Defaults fill absent configuration, not malformed observations.
    match damaged_backup_setting(config) {
        None => Ok(merge_backup_config(config)),
        Some(_) => Err(()),
    }
}
pub fn mutate<T>(
    root: &Path,
    mutator: impl FnOnce(&mut Map<String, Value>) -> (bool, T),
) -> Result<T, ()> {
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
    .map_err(|_| ())
}
