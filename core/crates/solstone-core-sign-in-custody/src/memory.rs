// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Memory-only sign-ins, held by the process that holds sign-ins.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

type Map = HashMap<(PathBuf, String), Vec<u8>>;

fn map() -> &'static Mutex<Map> {
    static MAP: OnceLock<Mutex<Map>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

fn key(journal: &Path, rel: &str) -> (PathBuf, String) {
    (
        journal
            .canonicalize()
            .unwrap_or_else(|_| journal.to_path_buf()),
        rel.to_owned(),
    )
}

pub(crate) fn get(journal: &Path, rel: &str) -> Option<Vec<u8>> {
    map()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&key(journal, rel))
        .cloned()
}

pub(crate) fn put(journal: &Path, rel: &str, bytes: Vec<u8>) {
    map()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(key(journal, rel), bytes);
}

pub(crate) fn remove(journal: &Path, rel: &str) {
    map()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&key(journal, rel));
}

pub(crate) fn clear_all() {
    map().lock().unwrap_or_else(|e| e.into_inner()).clear();
}
