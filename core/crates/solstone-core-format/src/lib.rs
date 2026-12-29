// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub const GLOW_ENABLED: bool = cfg!(feature = "glow-dev");
pub mod agent_memory;
pub mod attachment;
pub mod audio_archive;
pub mod briefing;
pub mod calendar;
pub mod chunker;
pub mod content;
pub mod folder;
pub mod folder_rows;
pub mod json;
pub mod localized_chunks;
pub mod markdown;
pub mod matcher;
pub mod objects;
pub mod obsidian;
pub mod paths;
pub mod photo_collection;
pub mod reaction_display;
pub mod screenshots;
pub mod segment;
pub mod stored_markdown;
pub mod structured_display;
pub mod talent_display;
pub mod unspaced;

#[cfg(test)]
pub(crate) mod test_support;

pub use content::SHAPE_SIDECAR_BASENAME;
pub use json::{ensure_ascii, json_compact_ascii, json_compact_utf8};

#[cfg(test)]
mod architecture;
