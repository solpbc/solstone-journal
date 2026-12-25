// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Chats from any export: what one is, which stored chat it is, and where its
//! messages go. Each source reads its own files into these.

mod ids;
mod model;
mod plan;

use std::collections::{BTreeSet, HashMap};
use std::io;

pub(crate) use ids::{by_ids, holds_note, is_copy};
#[cfg(test)]
pub(crate) use model::short;
pub(crate) use model::{Chat, Journal, Kept, Key, Message, by_words, key, nobody, says};
pub(crate) use plan::{
    ChatPictures, Days, Place, Reach, Selection, called, day, history, owner, place_messages,
    reach, write_chats,
};

use model::{Found, Says, Tally};

type Judge =
    fn(&Journal, &Chat, &HashMap<usize, Tally>, BTreeSet<usize>, Option<Says>, &str) -> Found;

/// What differs from one source of chats to another.
pub(crate) struct Rules {
    /// Names its receipt.
    pub product: &'static str,
    /// Its streams are this and twelve hexadecimal digits.
    pub prefix: &'static str,
    pub judge: Judge,
    /// Its chats and people have ids, and it can hold invitation notes.
    pub ids: bool,
    /// Its own name in the copy, and the lines it words for itself. The rest are
    /// Messenger's, which name no service.
    pub own: Option<(&'static str, &'static [&'static str])>,
}

impl Rules {
    fn id(&self, key: &str) -> String {
        let source = self
            .own
            .filter(|(_, keys)| keys.contains(&key))
            .map_or("facebook", |(source, _)| source);
        format!("journal.cli.importer.{source}.{key}")
    }

    pub fn copy(&self, key: &str) -> String {
        solstone_core_cli_copy::text(&self.id(key))
    }

    pub fn detail(&self, key: &str, value: &str) -> String {
        solstone_core_cli_copy::strings(&self.id(key), [("value", value)])
    }
}

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}
