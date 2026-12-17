// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Caller holds the authorization sidecar. After a stored plan exists
//! the same operation must finish it before a newer one can take over.

use super::issuance_guard::time;
use super::*;
use crate::generations::{
    Cid, Removal,
    carriers::{Drain, Registry},
    publication,
};
#[cfg(unix)]
use nix::unistd::fsync;
use std::cell::RefCell;

const OFF: MigrationError = MigrationError {
    reason: Code::MigrationStateUnavailable,
};
const DENY: MigrationError = MigrationError {
    reason: Code::MigrationForbidden,
};

pub(super) fn digest(cid: &str) -> Result<Cid, MigrationError> {
    certificate_digest(cid).ok_or(OFF)
}

// The ordinal is display-only. Keep the disambiguator when a pairing
// label already fills the stored owner-label budget. Validate the whole
// input before shortening so a bad suffix cannot disappear on transfer.
pub(super) fn transfer_label(
    selected: Option<&ClientEntry>,
    label: String,
) -> Result<String, MigrationError> {
    use crate::client_description::sanitize_string;
    const LIMIT: usize = 80;
    let mut value = sanitize_string(Some(label), usize::MAX)
        .map_err(|_| OFF)?
        .ok_or(OFF)?;
    if value.len() > LIMIT {
        let selected = selected.ok_or(OFF)?;
        if selected.label_ordinal <= 1 || value != selected.display_label() {
            return Err(OFF);
        }
        let suffix = format!(" ({})", selected.label_ordinal);
        let base = selected.base_label();
        let end = base.floor_char_boundary(LIMIT - suffix.len());
        value = format!("{}{suffix}", base[..end].trim_end());
    }
    sanitize_string(Some(value), LIMIT)
        .map_err(|_| OFF)?
        .ok_or(OFF)
}

pub struct ChoiceAccess<'a> {
    pub link: RekeyAccess<'a>,
    pub keyed: bool,
    pub live: &'a Registry,
    pub drain: RefCell<Option<Drain>>,
}

enum Target {
    Eligible,
    Applied,
    Blocked,
}

impl ChoiceAccess<'_> {
    pub fn wait_for_retired_writers(
        &self,
        cid: &str,
        deadline: std::time::Instant,
    ) -> Result<bool, MigrationError> {
        Ok(self.live.wait_writers(digest(cid)?, deadline))
    }

    fn fence(&self, cid: Cid) {
        let affected = Removal {
            certificates: [cid].into(),
            generations: Default::default(),
        };
        self.drain.replace(Some(self.live.retire(&affected)));
    }

    pub(super) fn validate(
        &self,
        journal: &Path,
        caller: &ClientEntry,
        retired: Option<&str>,
        resume: Option<&DecisionRecord>,
    ) -> Result<bool, MigrationError> {
        let chooser = self.link.current(journal, caller)?;
        let target = retired.map(digest).transpose()?;
        if target == Some(chooser) {
            return Err(DENY);
        }
        let now = time()?;
        let result = self
            .link
            .files
            .with_lock(|s| {
                publication::inspect_legacy(s, self.link.view, now, |home| {
                    if !home.may_choose(chooser, self.keyed) {
                        return Err(DENY);
                    }
                    let target_state = match target {
                        None => Target::Eligible,
                        Some(t) if home.removed(t) => Target::Blocked,
                        Some(t) if home.legacy_replaced(t) => Target::Applied,
                        Some(t) if home.permits_legacy(t) => Target::Eligible,
                        Some(_) => Target::Blocked,
                    };
                    Ok(target_state)
                })
            })
            .map_err(|_| OFF)?
            .map_err(|_| OFF)??;
        self.link.current(journal, caller)?;
        let mut target_absent = false;
        if let Some(target) = retired {
            let entries = present_entries(&authorization_path(journal))?;
            match entries.iter().find(|e| e.fingerprint == target) {
                Some(entry) if entry.instance_id != caller.instance_id => return Err(OFF),
                None => target_absent = true,
                _ => {}
            }
        }
        match result {
            Target::Eligible if target_absent && resume.is_some() => Ok(true),
            Target::Eligible if target_absent => Err(DENY),
            Target::Eligible => Ok(false),
            Target::Applied if resume.is_some() => Ok(true),
            Target::Applied => Err(DENY),
            Target::Blocked => {
                // No matching succession survived. Nothing was transferred
                // by this operation, so a stale intent must not block ingest.
                if let Some(record) = resume {
                    if record.checkpoint != DecisionCheckpoint::Prepared
                        || record.replaced_cid.as_deref() != retired
                        || record.caller_cid != caller.fingerprint
                    {
                        return Err(OFF);
                    }
                    discard(journal, record)?;
                }
                Err(DENY)
            }
        }
    }

    pub(super) fn commit(
        &self,
        journal: &Path,
        caller: &ClientEntry,
        record: &DecisionRecord,
    ) -> Result<(), MigrationError> {
        let retired = record.replaced_cid.as_deref();
        let already = self.validate(journal, caller, retired, Some(record))?;
        if already && let Some(cid) = retired {
            self.fence(digest(cid)?);
        }
        self.barrier(record)?;
        if already {
            return Ok(());
        }
        let chooser = self.link.current(journal, caller)?;
        let target = retired.map(digest).transpose()?;
        let now = time()?;
        let applied = self.link.files.with_lock(|store| {
            publication::guarded_choice(
                store,
                self.link.view,
                chooser,
                self.keyed,
                target,
                now,
                self.link.active,
            )
        });
        // The publication might already be visible even when its final
        // barrier failed. Kill the target before releasing authorization.
        if let Some(target) = target
            && matches!(applied, Ok(Ok(_) | Err(publication::Failure::Uncertain)))
        {
            self.fence(target);
        }
        applied.map_err(|_| OFF)?.map_err(|_| OFF)?;
        Ok(())
    }

    // Repeated success joins the previous cancellation. Do not infer a new
    // retirement from a completed legacy operation on an upgraded journal.
    pub(super) fn replay(
        &self,
        journal: &Path,
        caller: &ClientEntry,
        record: &DecisionRecord,
    ) -> Result<(), MigrationError> {
        self.validate(journal, caller, None, None)?;
        if let Some(retired) = &record.replaced_cid {
            self.fence(digest(retired)?);
        }
        self.barrier(record)
    }
}

pub(super) fn exclusive(
    records: &MigrationRecords,
    id: &str,
    chooser: &str,
    target: Option<&str>,
) -> Result<(), MigrationError> {
    let overlaps = |cid: &str| cid == chooser || target == Some(cid);
    if records.decisions.iter().any(|d| {
        d.checkpoint == DecisionCheckpoint::Prepared
            && d.decision_id != id
            && (overlaps(&d.caller_cid) || d.replaced_cid.as_deref().is_some_and(overlaps))
    }) {
        return Err(OFF);
    }
    Ok(())
}

#[cfg(unix)]
impl ChoiceAccess<'_> {
    // The writers sync file contents before rename. Confirm the containing
    // directory and its binding here, even when replay skipped a no-op write.
    pub(super) fn confirm_directory(&self, name: &str) -> Result<(), MigrationError> {
        use solstone_core_journal_io::FlatDirectory;
        let root = self.link.target.root();
        root.revalidate_canonical_binding().map_err(|_| OFF)?;
        let base = FlatDirectory::from_root(&root).map_err(|_| OFF)?;
        let dir = base.descend_normal(Path::new(name)).map_err(|_| OFF)?;
        #[cfg(test)]
        tests::issuance::event(match name {
            "streams" => tests::issuance::Event::Streams,
            "link" => tests::issuance::Event::Ledger,
            "config" => tests::issuance::Event::Push,
            _ => unreachable!(),
        })?;
        fsync(&dir).map_err(|_| OFF)?;
        fsync(&base).map_err(|_| OFF)?;
        dir.revalidate().map_err(|_| OFF)?;
        root.revalidate_canonical_binding().map_err(|_| OFF)
    }

    pub(super) fn barrier(&self, record: &DecisionRecord) -> Result<(), MigrationError> {
        use solstone_core_journal_io::FlatDirectory;
        use std::{ffi::OsStr, io::Read};
        let root = self.link.target.root();
        root.revalidate_canonical_binding().map_err(|_| OFF)?;
        let base = FlatDirectory::from_root(&root).map_err(|_| OFF)?;
        let link = base.descend_normal(Path::new("link")).map_err(|_| OFF)?;
        let ops = link
            .descend_normal(Path::new(RECORD_DIR))
            .map_err(|_| OFF)?;
        let decisions = ops
            .descend_normal(Path::new(DECISION_DIR))
            .map_err(|_| OFF)?;
        let name = format!("{}.json", record.decision_id);
        let entry = decisions
            .observe(OsStr::new(&name))
            .map_err(|_| OFF)?
            .ok_or(OFF)?;
        let mut file = decisions.open_regular_file(&entry).map_err(|_| OFF)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(|_| OFF)?;
        let found: DecisionRecord = serde_json::from_slice(&bytes).map_err(|_| OFF)?;
        if serde_json::to_value(found).map_err(|_| OFF)?
            != serde_json::to_value(record).map_err(|_| OFF)?
        {
            return Err(OFF);
        }
        file.sync_all().map_err(|_| OFF)?;
        #[cfg(test)]
        tests::issuance::event(tests::issuance::Event::Barrier)?;
        for dir in [&decisions, &ops, &link, &base] {
            fsync(dir).map_err(|_| OFF)?;
            dir.revalidate().map_err(|_| OFF)?;
        }
        decisions
            .verify_regular_file(&file, &entry)
            .map_err(|_| OFF)?;
        root.revalidate_canonical_binding().map_err(|_| OFF)
    }
}

#[cfg(windows)]
impl ChoiceAccess<'_> {
    pub(super) fn confirm_directory(&self, name: &str) -> Result<(), MigrationError> {
        let root = self.link.target.root();
        root.revalidate_canonical_binding().map_err(|_| OFF)?;
        let dir = solstone_core_journal_io::open_windows_flat_directory_bound(
            root.as_ref(),
            std::ffi::OsStr::new(name),
            root.canonical_path(),
        )
        .map_err(|_| OFF)?
        .ok_or(OFF)?;
        #[cfg(test)]
        tests::issuance::event(match name {
            "streams" => tests::issuance::Event::Streams,
            "link" => tests::issuance::Event::Ledger,
            "config" => tests::issuance::Event::Push,
            _ => unreachable!(),
        })?;
        dir.revalidate_bound().map_err(|_| OFF)?;
        root.revalidate_canonical_binding().map_err(|_| OFF)
    }

    pub(super) fn barrier(&self, record: &DecisionRecord) -> Result<(), MigrationError> {
        if !valid_uuid(&record.decision_id) {
            return Err(OFF);
        }
        let root = self.link.target.root();
        root.revalidate_canonical_binding().map_err(|_| OFF)?;
        let link = crate::ledger::authorization_guard::open_link(&root).map_err(|_| OFF)?;
        let base = seed::child(&link, RECORD_DIR)?.ok_or(OFF)?;
        let dir = seed::child(&base, DECISION_DIR)?.ok_or(OFF)?;
        let name = format!("{}.json", record.decision_id);
        let file = seed::read(&dir, std::ffi::OsStr::new(&name))?.ok_or(OFF)?;
        let found: DecisionRecord = serde_json::from_slice(&file.bytes).map_err(|_| OFF)?;
        if serde_json::to_value(found).map_err(|_| OFF)?
            != serde_json::to_value(record).map_err(|_| OFF)?
        {
            return Err(OFF);
        }
        #[cfg(test)]
        tests::issuance::event(tests::issuance::Event::Barrier)?;
        dir.revalidate_bound().map_err(|_| OFF)?;
        root.revalidate_canonical_binding().map_err(|_| OFF)
    }
}
pub(super) fn discard(journal: &Path, record: &DecisionRecord) -> Result<(), MigrationError> {
    let directory = format!("link/{RECORD_DIR}/{DECISION_DIR}");
    let name = format!("{directory}/{}.json", record.decision_id);
    #[expect(
        clippy::disallowed_methods,
        reason = "system internal: discard only an uncommitted operation checkpoint under the authorization guard"
    )]
    let removed = solstone_core_journal_io::remove_file(journal, &name).map_err(|_| OFF)?;
    if !matches!(removed, solstone_core_journal_io::Removed::Unlinked) {
        return Err(OFF);
    }
    solstone_core_journal_io::sync_dir(journal, &directory).map_err(|_| OFF)?;
    Ok(())
}

pub(super) fn validate_choice(
    d: &DecisionRecord,
    operations: &[OperationRecord],
) -> Result<(), MigrationError> {
    // SameDevice has no explicit target on the wire. The original
    // issuance binds its predecessor independently of both the
    // decision and its response, even on removal of a different cid.
    if d.choice == Choice::SameDevice && d.checkpoint == DecisionCheckpoint::Prepared {
        let id = d.operation_id.as_deref().ok_or(OFF)?;
        let issued = operations
            .iter()
            .find(|op| op.operation_id == id)
            .ok_or(OFF)?;
        if issued.issued_cid.as_deref() != Some(&d.caller_cid)
            || issued.caller_cid != issued.previous_cid
            || d.replaced_cid.as_deref() != Some(&issued.previous_cid)
        {
            return Err(OFF);
        }
    }

    let request: DecisionRequest = serde_json::from_slice(&d.raw_body).map_err(|_| OFF)?;
    if request.operation_id != d.decision_id
        || request.choice != d.choice
        || request.protocol_version != 1
        || match d.choice {
            Choice::NewDevice => !request.replaces_cid.is_missing() || d.replaced_cid.is_some(),
            Choice::ReplaceDevice => {
                d.replaced_cid.is_none()
                    || request.replaces_cid.as_cid() != d.replaced_cid.as_deref()
            }
            Choice::SameDevice => !request.replaces_cid.is_missing() || d.replaced_cid.is_none(),
        }
    {
        return Err(OFF);
    }
    // An old Prepared may precede label selection. Later checkpoints
    // and any committed transfer must retain their frozen response.
    if d.checkpoint != DecisionCheckpoint::Prepared || d.response.is_some() {
        let response = decision_response(d)?;
        if response.cid != d.caller_cid
            || response.replaced_cid != d.replaced_cid
            || response.operation_id != d.decision_id
            || response.state != state_for_choice(d.choice)
            || response.protocol_version != 1
            || (d.choice == Choice::SameDevice && response.previous_cid != d.replaced_cid)
        {
            return Err(OFF);
        }
    }
    Ok(())
}

pub(super) enum ChoiceLock<'a> {
    Legacy(solstone_core_journal_io::FileLock),
    Attached(&'a ChoiceAccess<'a>, crate::ledger::AuthorizationGuard),
}

impl<'a> ChoiceLock<'a> {
    pub(super) fn acquire(
        journal: &Path,
        access: Option<&'a ChoiceAccess<'a>>,
    ) -> Result<Self, MigrationError> {
        let Some(a) = access else {
            return hold_lock(authorization_path(journal), LockOptions::default())
                .map(Self::Legacy)
                .map_err(|_| OFF);
        };
        if a.link.target.root().canonical_path() != journal {
            return Err(OFF);
        }
        let guard =
            crate::ledger::AuthorizationGuard::acquire_checked(a.link.target, a.link.active)
                .map_err(|_| OFF)?;
        Ok(Self::Attached(a, guard))
    }

    pub(super) fn entries(&self, path: &Path) -> Result<Vec<ClientEntry>, MigrationError> {
        match self {
            Self::Legacy(_) => present_entries(path),
            Self::Attached(a, g) => a.checked_entries(g),
        }
    }

    pub(super) fn check(&self) -> Result<(), MigrationError> {
        if let Self::Attached(a, g) = self {
            if !(a.link.active)() || !a.link.files.owns_journal(&a.link.target.root()) {
                return Err(OFF);
            }
            g.check().map_err(|_| OFF)?;
        }
        Ok(())
    }

    pub(super) fn retire(
        &self,
        journal: &Path,
        cid: &String,
        present: bool,
    ) -> Result<(), MigrationError> {
        match self {
            Self::Legacy(lock) if present => AuthorizationLedger::new(journal)
                .remove_locked(lock, cid)
                .map(|_| ())
                .map_err(|_| OFF),
            Self::Legacy(_) => Ok(()),
            Self::Attached(a, g) => a.retire_choice(g, cid),
        }
    }
}
