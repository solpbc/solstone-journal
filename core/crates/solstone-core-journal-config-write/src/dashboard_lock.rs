// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Same-device recovery and publication of the dashboard PIN policy only.
use std::path::Path;
use std::sync::Arc;

use crate::{
    BoundConfigOutcome, JournalConfigMutation, LockOptions, mutate_journal_config_at_root_checked,
};
use solstone_core_journal_config::dashboard_lock::{self, Policy, SECTION};
use solstone_core_journal_io::journal_root::JournalRoot;

pub enum WriteError {
    Changed,
    Unavailable,
}

fn confirm(outcome: &BoundConfigOutcome) -> Result<(), WriteError> {
    if let BoundConfigOutcome::Published(p) = outcome
        && (p.confirmation_refusal.is_some()
            || p.durability_uncertainty.is_some()
            || p.observation_uncertainty.is_some())
    {
        return Err(WriteError::Unavailable);
    }
    Ok(())
}

/// Compare only the private section inside the config writer's lock. Changes
/// to other settings during a slow PIN verification must survive.
pub fn replace(
    root: &Arc<JournalRoot>,
    expected: Option<&Policy>,
    next: Option<&Policy>,
) -> Result<(), WriteError> {
    let next = next
        .map(serde_json::to_value)
        .transpose()
        .map_err(|_| WriteError::Unavailable)?;
    let saved =
        mutate_journal_config_at_root_checked(root, LockOptions::default(), &|| Ok(()), |map| {
            if !matches!(dashboard_lock::from_config(map), Ok(p) if p.as_ref() == expected) {
                return JournalConfigMutation {
                    changed: false,
                    value: Err(WriteError::Changed),
                };
            }
            if let Some(value) = next {
                map.insert(SECTION.into(), value);
            } else {
                map.remove(SECTION);
            }
            JournalConfigMutation {
                changed: true,
                value: Ok(()),
            }
        })
        .map_err(|_| WriteError::Unavailable)?;
    confirm(&saved.outcome)?;
    saved.value
}

/// The reset command can also clear a malformed PIN section. It must never
/// materialize an absent journal or overwrite a corrupt settings document.
pub fn reset_local(journal: &Path) -> Result<bool, String> {
    let root = Arc::new(JournalRoot::open(journal).map_err(|e| e.to_string())?);
    reset_local_bound(&root)
}

/// Recover only the journal admitted by the local host.
pub fn reset_local_bound(root: &Arc<JournalRoot>) -> Result<bool, String> {
    let config =
        solstone_core_journal_config::read_journal_config_bound(root).map_err(|e| e.to_string())?;
    if !config
        .config
        .as_ref()
        .is_some_and(|map| map.contains_key(SECTION))
    {
        return Ok(false);
    }
    // If another writer replaces the settings after the read, leave its new
    // document alone. In particular, a reset never recreates a missing file.
    let Some(fingerprint) = config.sha256 else {
        return Ok(false);
    };
    let result = crate::conditional_update_journal_config_at_root(
        root,
        &fingerprint,
        |map| {
            let mut next = map.clone();
            next.remove(SECTION)?;
            Some(next)
        },
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    confirm(&result).map_err(|_| "dashboard PIN reset could not be confirmed".to_owned())?;
    Ok(matches!(result, BoundConfigOutcome::Published(_)))
}
