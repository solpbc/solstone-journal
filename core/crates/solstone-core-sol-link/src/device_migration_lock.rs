// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Keep the legacy writer separate from the bound, durable writer.
//! Both release authorization while signing.

use super::*;
use solstone_core_journal_io::FileLock;

pub(super) enum RekeyLock<'a> {
    Legacy(&'a Path, FileLock),
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    Checked(Box<issuance_guard::Transaction<'a>>),
}

impl<'a> RekeyLock<'a> {
    pub(super) fn acquire(
        journal: &'a Path,
        #[cfg(any(target_os = "linux", target_os = "macos", windows))] access: Option<
            &'a RekeyAccess<'a>,
        >,
    ) -> Result<Self, MigrationError> {
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        if let Some(access) = access {
            return Ok(Self::Checked(Box::new(
                issuance_guard::Transaction::acquire(journal, access)?,
            )));
        }
        let guard = hold_lock(authorization_path(journal), LockOptions::default())
            .map_err(|_| MigrationError::new(Code::MigrationStateUnavailable))?;
        Ok(Self::Legacy(journal, guard))
    }

    pub(super) fn legacy(&self) -> Result<&FileLock, MigrationError> {
        match self {
            Self::Legacy(_, lock) => Ok(lock),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            Self::Checked(_) => Err(MigrationError::new(Code::MigrationStateUnavailable)),
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(super) fn checked(&self) -> Result<&issuance_guard::Transaction<'a>, MigrationError> {
        match self {
            Self::Checked(tx) => Ok(tx),
            Self::Legacy(_, _) => Err(MigrationError::new(Code::MigrationStateUnavailable)),
        }
    }

    pub(super) fn entries(&self) -> Result<Vec<ClientEntry>, MigrationError> {
        match self {
            Self::Legacy(path, _) => present_entries(&authorization_path(path)),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            Self::Checked(tx) => tx.entries(),
        }
    }

    pub(super) fn records(&self) -> Result<MigrationRecords, MigrationError> {
        match self {
            Self::Legacy(path, _) => read_migration_records(path),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            Self::Checked(tx) => tx.records(),
        }
    }

    pub(super) fn save(&self, record: &OperationRecord) -> Result<(), MigrationError> {
        match self {
            Self::Legacy(path, _) => write_operation(path, record),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            Self::Checked(tx) => tx.save(record),
        }
    }

    pub(super) fn add(
        &self,
        caller: &ClientEntry,
        record: &OperationRecord,
    ) -> Result<(), MigrationError> {
        match self {
            Self::Legacy(path, lock) => add_operation_row(path, lock, caller, record),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            Self::Checked(tx) => tx.add(caller, record),
        }
    }
}
