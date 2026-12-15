// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_journal_io::{
    self as io, WindowsFlatDirectory as Directory, windows_sync_dir::read_single_link_file,
};
use std::ffi::OsStr;

impl ChoiceAccess<'_> {
    fn directory(&self, name: &str) -> Result<Directory, MigrationError> {
        let root = self.link.target.root();
        if !self.link.files.owns_journal(&root) || io::read_only_locks_enabled() {
            return Err(OFF);
        }
        let dir =
            io::open_windows_flat_directory_bound(&root, OsStr::new(name), root.canonical_path())
                .map_err(|_| OFF)?
                .ok_or(OFF)?;
        if !dir.is_local_ntfs() {
            return Err(OFF);
        }
        Ok(dir)
    }

    pub(in crate::device_migration::host) fn confirm_directory(
        &self,
        name: &str,
    ) -> Result<(), MigrationError> {
        let names: &[&str] = match name {
            "streams" => &["continuity.json"],
            "link" => &[
                "authorized_clients.json",
                "devices.json",
                "source-declarations.json",
                "client-descriptions.json",
            ],
            "config" => &[
                "push-registry.json",
                "push-capabilities.json",
                "push-alert-pause.json",
            ],
            _ => return Err(OFF),
        };
        let dir = self.directory(name)?;
        let current = || {
            if self
                .directory(name)
                .is_ok_and(|other| other.identity() == dir.identity())
            {
                Ok(())
            } else {
                Err(String::new())
            }
        };
        #[cfg(test)]
        tests::issuance::event(match name {
            "streams" => tests::issuance::Event::Streams,
            "link" => tests::issuance::Event::Ledger,
            "config" => tests::issuance::Event::Push,
            _ => unreachable!(),
        })?;
        for file in names {
            let read = || read_single_link_file(&dir, OsStr::new(file)).map_err(|_| OFF);
            if let Some(held) = read()? {
                io::confirm_ntfs_observation(&dir, &held, &current).map_err(|_| OFF)?;
            } else if read()?.is_some() {
                return Err(OFF);
            }
        }
        current().map_err(|_| OFF)
    }

    pub(in crate::device_migration::host) fn barrier(
        &self,
        record: &DecisionRecord,
    ) -> Result<(), MigrationError> {
        if !valid_uuid(&record.decision_id) {
            return Err(OFF);
        }
        let open = || {
            let link = self.directory("link")?;
            let base = seed::child(&link, RECORD_DIR)?.ok_or(OFF)?;
            seed::child(&base, DECISION_DIR)?.ok_or(OFF)
        };
        let dir = open()?;
        let name = format!("{}.json", record.decision_id);
        let file = read_single_link_file(&dir, OsStr::new(&name))
            .map_err(|_| OFF)?
            .ok_or(OFF)?;
        let found: DecisionRecord = serde_json::from_slice(file.bytes()).map_err(|_| OFF)?;
        if serde_json::to_value(found).map_err(|_| OFF)?
            != serde_json::to_value(record).map_err(|_| OFF)?
        {
            return Err(OFF);
        }
        #[cfg(test)]
        tests::issuance::event(tests::issuance::Event::Barrier)?;
        io::confirm_ntfs_observation(&dir, &file, &|| {
            if open().is_ok_and(|other| other.identity() == dir.identity()) {
                Ok(())
            } else {
                Err(String::new())
            }
        })
        .map_err(|_| OFF)
    }
}
