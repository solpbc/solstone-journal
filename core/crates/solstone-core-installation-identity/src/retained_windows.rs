// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

/// Inspect a Windows installation while excluding setup and uninstall.
/// Use the checkpoint before dependent publications. The callback may
/// perform local work only, and must not re-enter the identity provider.
pub fn with_windows_installation_binding<T>(
    owner: &OwnerBase,
    root_token: &RootToken,
    inspect: impl FnOnce(&InstallationBinding, &InstallationJournalCensus, &dyn Fn() -> bool) -> T,
) -> Result<T, IdentityError> {
    with_exclusive_binding(
        owner,
        root_token,
        || read_installation_journal_census(owner, root_token, false),
        |binding, provider, namespace, owner_lock, marker_lock, census| {
            if !census.registry_known
                || !census.root_record.as_ref().is_some_and(|r| {
                    r.namespace == binding.namespace
                        && r.lifecycle == LifecycleState::Adopted
                        && r.id == binding.id
                        && r.generation == binding.generation
                        && r.journal_token == binding.journal_token
                })
            {
                return Err(IdentityError::AdmissionRefused(
                    "installation registry changed",
                ));
            }
            let record = open_existing_file(namespace, "record", true)?;
            let check = || -> Result<(), IdentityError> {
                let base = open_provider(owner, false)?;
                let dir = open_namespace(&base, &binding.namespace, false)?;
                let record_now = open_existing_file(&dir, "record", true)?;
                for (expected, current) in [
                    (&provider.file, &base.file),
                    (&namespace.file, &dir.file),
                    (
                        &owner_lock.file,
                        &open_existing_file(&base, "owner.lock", true)?,
                    ),
                    (
                        &marker_lock.file,
                        &open_existing_file(&dir, "adoption.marker", true)?,
                    ),
                    (&record, &record_now),
                ] {
                    if file_id_windows(expected)? != file_id_windows(current)? {
                        return Err(IdentityError::AdmissionRefused(
                            "installation storage changed",
                        ));
                    }
                }
                // LockFileEx already excludes other handles from the marker
                // range. Do not attempt a second read of that locked range.
                let mut bytes = Vec::new();
                record_now
                    .take(MAX_RECORD_BYTES as u64 + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| io_error("check installation binding", e))?;
                let current = decode_record(&bytes)?;
                if current.state != LifecycleState::Adopted
                    || InstallationBinding::from_record(binding.namespace.clone(), &current)
                        != binding
                {
                    return Err(IdentityError::AdmissionRefused(
                        "installation binding changed",
                    ));
                }
                Ok(())
            };
            check()?;
            let value = inspect(&binding, &census, &|| check().is_ok());
            check()?;
            Ok(value)
        },
    )
}
