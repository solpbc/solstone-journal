// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The same view of an activity for search admission and for its excerpt.
//! Leave the indexed words intact for source proofs, links and cursors.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use solstone_core_indexer_query::{ActivityText, ActivityTextReader};

use crate::activity_admit::{kept_records, read_contained_source};
use crate::people_view::OwnerIdentity;

pub(super) fn facet(path: &str) -> Option<&str> {
    path.strip_prefix("facets/")?
        .split_once('/')
        .map(|(dir, _)| dir)
}

pub(super) struct ActivitySearch {
    root: PathBuf,
    owner: OnceLock<OwnerIdentity>,
    unavailable: AtomicBool,
}

impl ActivitySearch {
    pub(super) fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            owner: OnceLock::new(),
            unavailable: AtomicBool::new(false),
        }
    }

    pub(super) fn owner(&self) -> &OwnerIdentity {
        self.owner.get_or_init(|| OwnerIdentity::load(&self.root))
    }

    pub(super) fn unavailable(&self) -> bool {
        self.unavailable.load(Ordering::Relaxed)
    }

    pub(super) fn reader(self: &Arc<Self>) -> ActivityTextReader {
        let search = Arc::clone(self);
        // Consecutive candidates often share a file. Keep just that one.
        let mut last = None;
        Box::new(move |path, idx, digest| {
            let mut read = || {
                let key = (path.to_owned(), <[u8; 32]>::try_from(digest).ok()?);
                if last.as_ref().is_none_or(|(cached, _)| cached != &key) {
                    let bytes = read_contained_source(&search.root, path)?;
                    if Sha256::digest(&bytes).as_slice() != digest {
                        return None;
                    }
                    last = Some((key, kept_records(std::str::from_utf8(&bytes).ok()?)?));
                }
                let (record, _) = last.as_ref()?.1.get(usize::try_from(idx).ok()?)?;
                Some(
                    search
                        .visible(path, record)
                        .map_or(ActivityText::Unchanged, ActivityText::Visible),
                )
            };
            read().unwrap_or_else(|| {
                search.unavailable.store(true, Ordering::Relaxed);
                ActivityText::Unavailable
            })
        })
    }

    /// None keeps the original text and its original match. Only the saved
    /// participants and links can change. Someone named in writing stays there.
    pub(super) fn visible(&self, path: &str, record: &Map<String, Value>) -> Option<String> {
        if solstone_core_facets::is_body_record(record) {
            return None;
        }
        let facet = facet(path);
        let hidden = |entry: &Value, name: &str, id: &str, person: bool| {
            let written = entry[name].as_str().unwrap_or_default();
            let id = entry[id].as_str();
            if person {
                self.owner().hides_person(facet, written, id)
            } else {
                self.owner().hides(facet, written, id)
            }
        };
        let mut changed = None;
        for field in ["participation", "relations"] {
            let Some(entries) = record.get(field).and_then(Value::as_array) else {
                continue;
            };
            let omit = |entry: &Value| {
                if field == "participation" {
                    hidden(entry, "name", "entity_id", true)
                } else {
                    hidden(entry, "from", "from_entity_id", false)
                        || hidden(entry, "to", "to_entity_id", false)
                }
            };
            if entries.iter().any(omit) {
                let copy = changed.get_or_insert_with(|| record.clone());
                if let Some(Value::Array(items)) = copy.get_mut(field) {
                    items.retain(|entry| !omit(entry));
                }
            }
        }
        solstone_core_format::content::ordinary_entries(path, &[changed?]).pop()
    }
}
