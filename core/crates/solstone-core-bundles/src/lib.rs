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

mod batch;
mod camera;
mod check;
mod command;
mod decode;
mod disk;
mod entry;
mod insides;
mod intake;
mod keys;
mod kind;
mod limits;
mod list;
mod meter;
mod pdf;
mod photo;
mod piece;
mod place;
mod read;
mod readat;
mod recover;
mod save;
mod saved;
mod scratch;
mod seal;
mod secret;
mod take;
mod tarball;
mod text;
mod walk;
mod workspace;
mod zipfile;

pub use batch::{Nothing, Saved, SavedBundles, Years};
pub use check::Checked;
pub use command::{answer, run_command, stop_when_asked};
pub use disk::{Disks, Step, ThisComputer};
pub use entry::{Entry, Format, Kind, Opened, Problem, What};
pub use insides::{Found, Why};
pub use limits::Limits;
pub use list::{
    Checkpoint, Finished, Insides, ListError, Locks, Options, Resume, Sink, Source, Summary, list,
    locks,
};
pub use place::{DriveKind, JournalKey, LeftThere, NotBound, Recovery, ShownPlace};
pub use read::{Content, Lines, Part, Parts, Places, is_gone};
pub use recover::{RecoverError, Recovered, recover};
pub use take::{Sought, Taken};
pub use workspace::{
    Bundle, Counts, JournalDisk, Left, Named, Page, Pause, Progress, Rest, Room, Saving, Wait,
    WorkError, Workspace, new_id,
};
