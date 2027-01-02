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

mod asks;
mod batch;
mod by_hand;
mod called;
mod camera;
mod check;
mod command;
mod decode;
mod disk;
mod doing;
mod drives;
mod entry;
mod insides;
mod intake;
mod join;
mod keys;
mod kind;
mod known;
mod limits;
mod list;
mod locked;
mod meter;
mod next;
mod out;
mod password;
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
mod stars;
mod take;
mod tarball;
mod text;
mod typed;
mod walk;
mod workspace;
mod zipfile;

pub use age::secrecy::ExposeSecret;
pub use asks::{Ask, Asked, Ended};
pub use batch::{NoList, Nothing, Saved, SavedBundles, Years};
pub use by_hand::by_hand;
pub use check::Checked;
pub use command::{answer, give_way, run_command, stop_when_asked};
pub use disk::{Disks, Step, ThisComputer, no_answer_for, usual, whole};
pub use doing::KEPT_FAILING;
pub use drives::{Looked, Looks, NoPlace, ShownDrive};
pub use entry::{Entry, Format, Kind, Opened, Problem, What};
pub use insides::{Found, Why};
pub use join::Coming;
pub use kind::opens;
pub use known::{Held, HowFar, KnownPlace, PlaceKey, WhichKey};
pub use limits::Limits;
pub use list::{
    Checkpoint, Finished, Insides, ListError, Locks, Options, Resume, Sink, Source, Summary,
    is_password, list, locks,
};
pub use locked::Password;
pub use next::{Facts, OnRecord, OnWay, OnWayOut, Records, Todo};
pub use out::{
    Behind, Goal, Missing, MissingOne, NoGoal, NotIn, NotOut, Out, OutAsked, OutRest, OutWait,
    RenamedOne, TakeOut, Tally, ToTakeOut, Told, Words,
};
pub use place::{Checks, DriveKind, JournalKey, LeftThere, NotBound, Recovery, ShownPlace, Tried};
pub use read::{Content, Lines, Part, Parts, Places, is_gone};
pub use recover::{RecoverError, Recovered, recover};
#[cfg(feature = "full-tests")]
#[doc(hidden)]
pub use seal::{lists_tried, lock_lists_cheaply};
pub use stars::{Tone, ages, stars, tone};
pub use take::{Sought, Taken};
pub use typed::{Archive, NotOpened, OwnKey, Sealed, Typed, WhoseKey};
#[cfg(feature = "full-tests")]
#[doc(hidden)]
pub use workspace::at_each_record;
pub use workspace::{
    Bundle, Counts, Handed, JournalDisk, Left, Named, Page, Pause, Progress, Rest, Room, Saving,
    Since, Wait, WorkError, Workspace, new_id,
};
