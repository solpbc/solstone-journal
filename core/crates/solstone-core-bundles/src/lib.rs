// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Lists every file inside a bundle: a folder, or some files that arrived
//! together, and whatever is packed inside them, at every depth.
//!
//! The files can come from anyone, and they're read inside the journal's own
//! process. So the readers keep themselves within [`Limits`]: how deep they go,
//! how much they unpack, how much memory and scratch space they use. Three
//! rules hold everywhere:
//!
//! - **A name inside a bundle is only ever data.** It's reported as written,
//!   and nothing is opened, created or looked up by it.
//! - **One bad item doesn't stop the rest.** It's reported with a [`Problem`].
//! - **Nothing is changed in the source,** and links are never followed.

mod command;
mod decode;
mod entry;
mod intake;
mod kind;
mod limits;
mod list;
mod meter;
mod readat;
mod scratch;
mod tarball;
mod walk;
mod workspace;
mod zipfile;

pub use command::run_command;
pub use entry::{Entry, Format, Kind, Opened, Problem, What};
pub use limits::Limits;
pub use list::{
    Checkpoint, Finished, ListError, Locks, Options, Resume, Sink, Source, Summary, list, locks,
};
pub use workspace::{
    Bundle, Counts, JournalDisk, Page, Pause, Rest, Room, Wait, WorkError, Workspace,
};
