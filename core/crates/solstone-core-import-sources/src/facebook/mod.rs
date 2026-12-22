// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Offline reader for what an owner posted, from a Facebook JSON export.

mod archive;
mod plan;
mod records;

pub use archive::{Export, Refusal, claims_path};
pub use plan::{PASSAGE, SNAPSHOT, SOURCE, plan};
pub use records::{Contents, Record, Surface, read};

use std::io;

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

#[cfg(test)]
mod tests;
