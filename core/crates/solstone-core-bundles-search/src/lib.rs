// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Finds files in saved bundles, by their names and by the words in them, and
//! says what's there twice. No drive has to be there for it.
//!
//! It only reads what the journal keeps of each bundle. Its own search files
//! are in `indexer/bundles/`. They can go at any time, and are made again by
//! the next search. Nothing else in the journal opens them, so nothing in a
//! bundle turns up in the journal's own search, days or answers.

mod command;
mod copies;
mod find;
mod folders;
mod index;
mod words;

pub use command::run_command;
pub use copies::{Copies, Copy, InBundle, Pair, Shared, Total};
pub use find::{About, By, Hit, Hits, In, Place, Query};
pub use folders::{Around, Folder, Inner, Inside, Open, Row};
pub use index::{NotSearched, Search, Why};
pub use words::is_in_name;

#[derive(Debug, thiserror::Error)]
pub enum SearchError {
    /// Or it isn't saved yet.
    #[error("no_such_bundle")]
    NoSuchBundle,
    #[error("no_such_file")]
    NoSuchFile,
    #[error("no_preview")]
    NoPreview,
    /// The bundle can't be searched, and this is why.
    #[error("not_searched")]
    NotSearched(Why),
    #[error("stopped")]
    Stopped,
    #[error("search_failed")]
    Failed(#[from] std::io::Error),
}
