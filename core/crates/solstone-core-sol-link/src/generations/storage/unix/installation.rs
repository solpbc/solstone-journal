// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

pub(super) const UPGRADE: &str = "relay-upgrade";

pub(super) fn separate(a: &JournalRoot, b: &JournalRoot) -> Result<()> {
    let identity = File::from(a.as_fd().try_clone_to_owned().map_err(|_| BAD)?)
        .metadata()
        .map_err(|_| BAD)?;
    for p in b.canonical_path().ancestors() {
        let m = std::fs::symlink_metadata(p).map_err(|_| BAD)?;
        if !m.is_dir() || (identity.dev(), identity.ino()) == (m.dev(), m.ino()) {
            return Err(BAD);
        }
    }
    Ok(())
}

pub(super) fn mark(
    dir: &FlatDirectory,
    name: &str,
    bytes: &[u8],
    current: &dyn Fn() -> Result<()>,
) -> Result<Option<Held>> {
    let absent = || {
        current()?;
        if dir.observe(OsStr::new(name)).map_err(|_| BAD)?.is_some() {
            return Err(BAD);
        }
        Ok(())
    };
    absent()?;
    let publication =
        io::atomic::write_private_noreplace_checked(dir, OsStr::new(name), bytes, &|| {
            absent().map_err(|_| String::new())
        })
        .map_err(|_| BAD)?;
    if !publication.is_fully_confirmed() {
        return Err(BAD);
    }
    let io::atomic::FinalNameConfirmation::Confirmed { observation } = publication.final_name
    else {
        return Err(BAD);
    };
    let held = Held::capture(dir, name)?.ok_or(BAD)?;
    if held.observed != observation || observation.bytes != bytes {
        return Err(BAD);
    }
    held.file.sync_all().map_err(|_| BAD)?;
    sync(dir)?;
    current()?;
    Ok(Some(held))
}

impl HomeFiles {
    /// Check for prior installation. Absence alone never authorizes an upgrade.
    /// A surviving protected directory also proves this is not first use.
    pub fn before_first_upgrade(
        &self,
        journal: &JournalRoot,
        witness: &JournalRoot,
    ) -> Result<bool> {
        self.upgrade_roots(journal, witness, &[])?;
        let base = FlatDirectory::from_root(&self.external).map_err(|_| BAD)?;
        let outside = FlatDirectory::from_root(witness).map_err(|_| BAD)?;
        let name = OsStr::new(&self.name);
        let absent = |dir: &FlatDirectory| dir.observe(name).map(|v| v.is_none()).map_err(|_| BAD);
        match (absent(&base)?, absent(&outside)?) {
            (false, false) => Ok(false),
            (true, true)
                if self
                    .check_identity()?
                    .observe(OsStr::new(PRIVATE))
                    .map_err(|_| BAD)?
                    .is_none() =>
            {
                Ok(true)
            }
            _ => Err(BAD),
        }
    }

    pub(super) fn upgrade_roots(
        &self,
        journal: &JournalRoot,
        witness: &JournalRoot,
        locks: &[&str],
    ) -> Result<()> {
        if io::read_only_locks_enabled() || journal.identity() != self.root.identity() {
            return Err(BAD);
        }
        journal.revalidate_canonical_binding().map_err(|_| BAD)?;
        witness.revalidate_canonical_binding().map_err(|_| BAD)?;
        if retained(witness.canonical_path(), true)?.identity() != witness.identity() {
            return Err(BAD);
        }
        self.check_identity()?;
        for (a, b) in [
            (journal, witness),
            (journal, &self.external),
            (&self.external, witness),
        ] {
            separate(a, b)?;
            separate(b, a)?;
        }
        let dir = FlatDirectory::from_root(journal).map_err(|_| BAD)?;
        for name in locks {
            check_file(&dir, name)?;
        }
        Ok(())
    }
}
