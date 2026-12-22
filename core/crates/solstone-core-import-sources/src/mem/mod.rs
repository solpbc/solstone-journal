// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Offline reader for the ZIP the Mem notes app exports.
//!
//! `manifest.json` names every note with its title, dates and collections. A
//! note is placed by those dates and by nothing else: a ZIP without them is
//! refused, never dated by guesswork.

mod archive;
mod markdown;
mod plan;

pub use archive::{Export, claims_path};
pub use plan::{SOURCE, STREAM, plan};

use std::io;

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

#[cfg(test)]
mod tests;
