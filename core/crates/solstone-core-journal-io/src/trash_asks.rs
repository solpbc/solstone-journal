// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which days the journal is making again because recordings on them went to
//! the trash or came back, read straight from the owner-ask store.
//!
//! The store's owner is `solstone-core-system::owner_ask`; this is the one
//! read a crate below it needs (the index writer, which leaves those days'
//! briefing and week page out of search meanwhile). It reads only what an ask
//! the trash filed says about itself.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;
use solstone_core_time::{covering_week_starts, day_key, parse_day};

use crate::durability::{ArtifactId, artifact};

/// The owner ask format shared by discovery and readers.
pub const STORE_VERSION: u32 = 1;
pub const WEEK_BUILT: &str = "built";

/// The cause prefix an ask the trash files carries.
pub const TRASH_CAUSE: &str = "trash:";

/// What the trash's pending asks keep out of search.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrashPending {
    /// Days (`YYYYMMDD`) whose briefing is being made again.
    pub briefings: BTreeSet<String>,
    /// Week starts (`YYYYMMDD`) whose page is being made again.
    pub weeks: BTreeSet<String>,
}

// Read just the fields that decide visibility. Older asks have no
// per-page steps and a correction need not have a cause.
#[derive(Deserialize)]
struct Store {
    version: u32,
    asks: BTreeMap<String, Ask>,
}

#[derive(Deserialize)]
struct Ask {
    day: String,
    cause: Option<String>,
    #[serde(default)]
    thaw: bool,
    #[serde(default)]
    thaw_done: bool,
    #[serde(default)]
    week: Step,
    #[serde(default)]
    week_pages: BTreeMap<String, Step>,
}

#[derive(Default, Deserialize)]
struct Step {
    ended: Option<String>,
}

/// Read the trash's pending asks. No store is none pending; a store that can't
/// be read or understood is an error, so a caller keeping things out of search
/// keeps them out and tries again.
pub fn trash_pending(journal: &Path) -> Result<TrashPending, String> {
    let path = journal.join(artifact(ArtifactId::OwnerAsks).path);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(TrashPending::default());
        }
        Err(error) => return Err(error.to_string()),
    };
    let store: Store = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if store.version != STORE_VERSION {
        return Err(format!("unsupported owner ask version {}", store.version));
    }
    let mut pending = TrashPending::default();
    for ask in store.asks.into_values() {
        if !ask
            .cause
            .as_deref()
            .is_some_and(|cause| cause.starts_with(TRASH_CAUSE))
        {
            continue;
        }
        let day = parse_day(&ask.day).ok_or("invalid work day")?;
        if ask.thaw && !ask.thaw_done {
            pending.briefings.insert(ask.day);
        }
        if ask.week.ended.is_some() {
            continue;
        }
        for start in covering_week_starts(day).map(day_key) {
            // Until discovery has checked a copy, keep it out too.
            if ask
                .week_pages
                .get(&start)
                .and_then(|step| step.ended.as_deref())
                != Some(WEEK_BUILT)
            {
                pending.weeks.insert(start);
            }
        }
    }
    Ok(pending)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_week_steps_and_unreadable_deletion_lists() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(artifact(ArtifactId::OwnerAsks).path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let read = |content| {
            std::fs::write(&path, content).unwrap();
            trash_pending(root.path())
        };
        let legacy = r#"{"version":1,"asks":{"a":{"day":"20260103","cause":"trash:op","items":["a"]},"b":{"day":"20260104","later":true}}}"#;
        let pending = read(legacy).unwrap();
        assert_eq!(pending.weeks.len(), 7);
        assert!(pending.weeks.contains("20251228"));
        assert!(pending.weeks.contains("20251229"));
        for broken in [
            r#"{"version":2,"asks":{}}"#,
            r#"{"version":1,"asks":{"a":null}}"#,
            r#"{"version":1,"asks":{"a":{"day":"20260103","cause":42}}}"#,
            r#"{"version":1,"asks":{"a":{"day":"20260103","cause":"trash:a","week":{"ended":true}}}}"#,
        ] {
            assert!(read(broken).is_err());
        }
        assert_eq!(read(legacy).unwrap(), pending);
    }

    #[test]
    fn only_the_trashs_pending_steps_are_read() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(trash_pending(root.path()).unwrap(), TrashPending::default());
        let path = root.path().join(artifact(ArtifactId::OwnerAsks).path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            serde_json::json!({"version": 1, "asks": {
                "a": {"day": "20261111", "cause": "trash:op", "thaw": true, "thaw_done": false, "week": {}},
                "b": {"day": "20261020", "cause": "trash:op", "thaw": true, "thaw_done": true, "week": {"ended": "built"}},
                "c": {"day": "20261021", "thaw": true, "thaw_done": false, "week": {}},
                "d": {"day": "20261003", "cause": "trash:x", "thaw": true, "thaw_done": true, "week": {}}
            }})
            .to_string(),
        )
        .unwrap();
        let pending = trash_pending(root.path()).unwrap();
        assert_eq!(pending.briefings, BTreeSet::from(["20261111".to_owned()]));
        assert_eq!(
            pending.weeks,
            BTreeSet::from(
                [
                    "20261105", "20261106", "20261107", "20261108", "20261109", "20261110",
                    "20261111", "20260927", "20260928", "20260929", "20260930", "20261001",
                    "20261002", "20261003",
                ]
                .map(str::to_owned)
            )
        );
        std::fs::write(&path, b"{").unwrap();
        assert!(trash_pending(root.path()).is_err());
    }
}
