// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Offline reader for what an owner posted and the chats they wrote in, from a
//! Facebook JSON export.

mod archive;
mod chat_plan;
mod combine;
pub mod instagram;
mod messages;
pub(crate) mod pictures;
mod plan;
mod records;

pub use archive::{Export, Refusal, claims_path};
pub use combine::{NotCombined, combine};
pub use pictures::{PlannedPicture, pictures_fit, stage as stage_pictures};
pub use plan::{PASSAGE, SNAPSHOT, SOURCE, plan};
pub use records::{Contents, Record, Surface, read};

use std::io;

/// Messenger chats, whose streams are `import.facebook_messenger.<chat>`.
pub const MESSENGER: &str = "facebook_messenger";

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

#[cfg(test)]
mod chat_tests;
#[cfg(test)]
mod combine_tests;
#[cfg(test)]
mod tests;
