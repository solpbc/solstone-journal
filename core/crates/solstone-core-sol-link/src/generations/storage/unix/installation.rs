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

impl HomeFiles {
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
