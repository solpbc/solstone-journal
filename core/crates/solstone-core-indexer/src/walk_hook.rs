// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Lets a test count, hold or fail the walks of its own journal, or change the
//! journal while one goes on.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

/// Where a walk of everything the index covers has got to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Walk {
    Started,
    /// One more pattern is through, and this many files of days are found.
    Found(usize),
}

type Hook = Arc<dyn Fn(Walk) -> io::Result<()> + Send + Sync>;

static HOOKS: Mutex<Option<HashMap<PathBuf, Hook>>> = Mutex::new(None);

/// Removes its journal's hook when dropped.
pub struct Installed(PathBuf);

impl Drop for Installed {
    fn drop(&mut self) {
        if let Some(hooks) = HOOKS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            hooks.remove(&self.0);
        }
    }
}

/// Call `hook` in every walk of `journal`. Its error is the walk's.
#[must_use]
pub fn install(
    journal: &Path,
    hook: impl Fn(Walk) -> io::Result<()> + Send + Sync + 'static,
) -> Installed {
    HOOKS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_default()
        .insert(journal.to_path_buf(), Arc::new(hook));
    Installed(journal.to_path_buf())
}

pub(crate) fn run(journal: &Path, walk: Walk) -> io::Result<()> {
    let hook = HOOKS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .and_then(|hooks| hooks.get(journal).cloned());
    hook.map_or(Ok(()), |hook| hook(walk))
}
