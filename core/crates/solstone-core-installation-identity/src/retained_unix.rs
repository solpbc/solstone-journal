// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use std::os::unix::fs::MetadataExt;

/// Hold setup and uninstall exclusion through local synchronous work.
/// Check the retained names before each publication. An invalid binding at
/// callback exit withholds the result. Keep any separate durable publication
/// outcome outside this callback.
/// Do not reenter locking provider operations inside the callback.
pub fn with_unix_installation_binding<T>(
    owner: &OwnerBase,
    root_token: &RootToken,
    inspect: impl FnOnce(&InstallationBinding, &dyn Fn() -> bool) -> T,
) -> Result<T, IdentityError> {
    #[cfg(target_os = "linux")]
    let lease = admit_installation_binding(owner, root_token)?;
    let run = |binding: InstallationBinding,
               provider: &SecureDir,
               namespace: &SecureDir,
               lock: &IdentityLock,
               marker: &IdentityLock| {
        let registry = open_child_dir(provider, "namespaces", true)?;
        let record = open_existing_file(namespace, "record", true)?;
        let check = || -> Result<(), IdentityError> {
            #[cfg(target_os = "linux")]
            if owner_coordinator_key(&lease._owner_admission._cross_process_gate)?
                != owner_coordinator_key(&open_absolute_dir(&owner.home)?.file)?
            {
                return Err(IdentityError::AdmissionRefused(
                    "owner admission root changed",
                ));
            }
            let base = open_provider(owner, false)?;
            let names = open_child_dir(&base, "namespaces", true)?;
            let dir = open_child_dir(&names, &binding.namespace.as_hex(), true)?;
            let lock_now = open_existing_file(&base, "owner.lock", true)?;
            let marker_now = open_existing_file(&dir, "adoption.marker", true)?;
            let record_now = open_existing_file(&dir, "record", true)?;
            for (held, named) in [
                (&provider.file, &base.file),
                (&registry.file, &names.file),
                (&namespace.file, &dir.file),
                (&**lock, &lock_now),
                (&**marker, &marker_now),
                (&record, &record_now),
            ] {
                let stat = |f: &File| f.metadata().map_err(|e| io_error("verify installation", e));
                let a = stat(held)?;
                let b = stat(named)?;
                if (a.dev(), a.ino()) != (b.dev(), b.ino())
                    || (a.is_file() && (a.nlink() != 1 || a.mode() & 0o7777 != 0o600))
                {
                    return Err(IdentityError::AdmissionRefused(
                        "installation storage changed",
                    ));
                }
            }
            if lock_now
                .metadata()
                .map_err(|e| io_error("verify owner lock", e))?
                .len()
                != 0
                || !read_namespace(&dir, binding.namespace.clone())?
                    .record
                    .is_some_and(|r| {
                        r.state == LifecycleState::Adopted
                            && InstallationBinding::from_record(binding.namespace.clone(), &r)
                                == binding
                    })
            {
                return Err(IdentityError::AdmissionRefused(
                    "installation binding changed",
                ));
            }
            Ok(())
        };
        check()?;
        let result = inspect(&binding, &|| check().is_ok());
        check()?;
        Ok(result)
    };
    #[cfg(target_os = "linux")]
    {
        run(
            lease.binding,
            &lease._provider,
            &lease._namespace,
            &lease._owner_lock,
            &lease._marker_lock,
        )
    }
    #[cfg(target_os = "macos")]
    with_exclusive_binding(
        owner,
        root_token,
        || Ok(()),
        |b, p, n, l, m, ()| run(b, p, n, l, m),
    )
}
