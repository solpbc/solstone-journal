// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Opens the SQLite file a connected source keeps for its sync. The source
//! supplies its tables and the query that says they are all there.

use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::{error::Error, path::Path, time::Duration};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

/// Opens for writing. The first use makes the private directory, then the
/// whole schema in one transaction, so a reader never sees part of it. A ready
/// database takes no write lock.
pub(crate) fn open(path: &Path, ready: &str, schema: &str) -> Result<Connection> {
    if let Some(directory) = path.parent() {
        solstone_core_journal_io::create_directory_with_mode(directory, 0o700)?;
    }
    let (mut db, ready) = connect(path, OpenFlags::default(), ready)?;
    if !ready {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(schema)?;
        tx.commit()?;
    }
    Ok(db)
}

/// Opens for reading and creates nothing. `None` means there is nothing to
/// read yet: no file, or one whose tables are still being made.
pub(crate) fn open_read_only(path: &Path, ready: &str) -> Result<Option<Connection>> {
    if !path.try_exists()? {
        return Ok(None);
    }
    let (db, ready) = connect(path, OpenFlags::SQLITE_OPEN_READ_ONLY, ready)?;
    Ok(ready.then_some(db))
}

fn connect(path: &Path, flags: OpenFlags, ready: &str) -> rusqlite::Result<(Connection, bool)> {
    let db = Connection::open_with_flags(path, flags)?;
    db.busy_timeout(Duration::from_secs(5))?;
    let ready = db.query_row(ready, [], |row| row.get(0))?;
    Ok((db, ready))
}

#[cfg(test)]
mod tests {
    use super::*;

    const READY: &str = "SELECT COUNT(*) = 1 FROM sqlite_master WHERE name = 'kept'";

    #[test]
    fn reading_makes_nothing_and_an_unreadable_path_is_not_an_empty_source() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("source/state.sqlite3");
        let directory = path.parent().unwrap();

        assert!(open_read_only(&path, READY).unwrap().is_none());
        assert!(!directory.exists());

        #[cfg(unix)]
        {
            std::fs::write(directory, b"").unwrap();
            assert!(open_read_only(&path, READY).is_err());
            std::fs::remove_file(directory).unwrap();
        }

        drop(open(&path, READY, "CREATE TABLE kept(x INTEGER)").unwrap());
        let reader = open_read_only(&path, READY).unwrap().unwrap();
        assert!(reader.is_readonly(rusqlite::MAIN_DB).unwrap());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(directory).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
        }
    }
}
