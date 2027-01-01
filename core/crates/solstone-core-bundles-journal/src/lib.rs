// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal can do with a bundle besides keeping it: say which exports
//! are in there, bring one in, and remove the bundle.
//!
//! Nothing in a bundle gets into the journal by itself. What's brought in is an
//! import like any other, and the owner starts it.

mod bring;
mod command;
mod parts;
mod remove;
mod words;
mod work;

use std::path::PathBuf;

use solstone_core_bundles::{WorkError, Workspace};
use solstone_core_trash::TrashError;

pub use bring::Import;
pub use command::run_command;
pub use parts::{NotAsked, Part, Parts, Skipped, Why};
pub use work::{Tools, is_work_left, work};

#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error(transparent)]
    Work(#[from] WorkError),
    /// The import step's own code, and the import that has the file already.
    #[error("{code}")]
    NotStaged {
        code: String,
        import: Option<String>,
    },
    /// The Trash didn't take it, and it's where it was.
    #[error("not_removed")]
    NotRemoved(#[source] TrashError),
    /// The Trash has it, and nothing more can be said about it right now.
    #[error("in_the_trash")]
    NotFinished,
}

impl From<std::io::Error> for JournalError {
    fn from(error: std::io::Error) -> Self {
        Self::Work(error.into())
    }
}

type Done<T> = Result<T, JournalError>;

/// The journal's side of its bundles.
pub struct Bundles<'a> {
    journal: PathBuf,
    workspace: &'a Workspace<'a>,
}

impl<'a> Bundles<'a> {
    pub fn new(journal: impl Into<PathBuf>, workspace: &'a Workspace<'a>) -> Self {
        Self {
            journal: journal.into(),
            workspace,
        }
    }
}
