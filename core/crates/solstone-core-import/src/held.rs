// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Imports that are built but not offered yet. Setting a switch to `false`
//! offers that import in the journal window, the terminal and detection.

/// LinkedIn exports, held until read against a real export.
pub const LINKEDIN: bool = true;

/// The separate download of end-to-end encrypted Messenger chats, held until read
/// against a real one. The chats in a Facebook export are offered. The import guide
/// says this ZIP can't come in, so that line changes with the switch.
pub const ENCRYPTED_MESSENGER: bool = true;

/// Whether this source, by its registry name, is not offered. What it already
/// brought into a journal is still read, searched, exported and deleted.
#[must_use]
pub fn is_held(source: &str) -> bool {
    LINKEDIN && source == "linkedin"
}
