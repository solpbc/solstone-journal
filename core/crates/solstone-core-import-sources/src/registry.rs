// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Ordered source registry; real detector signatures are defined by a later wave.
//!
//! The module is named `archive`, while the owner-facing registry name is
//! `journal_archive`; the latter intentionally matches the fixture contract.

use crate::ImportSourcesError;
use crate::SourceError;
use solstone_core_import::RegistrySource;
use std::path::Path;

/// Return the first ordered source claimed by the injected predicate.
pub fn first_claimed<'a>(
    order: &'a [&'a str],
    mut claims: impl FnMut(&str) -> bool,
) -> Option<&'a str> {
    order.iter().copied().find(|name| claims(name))
}

/// Bridge native resolver names to the source-local fallible detectors.
///
/// The resolver itself converts this error to a non-claim during its ordered
/// sweep, preserving the source boundary without changing resolver policy.
pub fn claims(source: RegistrySource, path: &Path) -> Result<bool, SourceError> {
    match source {
        RegistrySource::GoogleTakeout => Ok(crate::takeout::claims_path(path)),
        RegistrySource::Instagram => Ok(false),
        RegistrySource::Facebook => Ok(crate::facebook::claims_path(path)),
        RegistrySource::Whatsapp => Ok(false),
        RegistrySource::Linkedin => Ok(crate::linkedin::claims_path(path)),
        RegistrySource::Telegram => Ok(false),
        RegistrySource::Mem => Ok(crate::mem::claims_path(path)),
        RegistrySource::Ics => Ok(crate::ics::detect(path)),
        RegistrySource::Claude => crate::claude::detect(path),
        RegistrySource::Chatgpt => crate::chatgpt::detect(path),
        RegistrySource::Gemini => crate::gemini::detect(path),
        RegistrySource::JournalArchive => Ok(crate::archive::claims_journal_archive(path)),
        RegistrySource::Strava => Ok(crate::strava::claims_path(path)),
        RegistrySource::Evernote => Ok(crate::evernote::claims_path(path)),
        RegistrySource::AppleNotes => Ok(crate::apple_notes::claims_path(path)),
        RegistrySource::DayOne => Ok(crate::day_one::claims_path(path)),
        RegistrySource::Daylio => {
            if !path.is_file() {
                return Ok(false);
            }
            let mut file = match std::fs::File::open(path) {
                Ok(f) => f,
                Err(_) => return Ok(false),
            };
            use std::io::Read;
            let mut buf = vec![0u8; crate::daylio::MAX_DETECT_BYTES];
            let n = match file.read(&mut buf) {
                Ok(n) => n,
                Err(_) => return Ok(false),
            };
            Ok(crate::daylio::detects(&buf[..n]))
        }
        RegistrySource::AppleJournal => Ok(crate::apple_journal::claims_path(path)),
        RegistrySource::OldBlogs => Ok(crate::old_blogs::claims_path(path)),
        RegistrySource::Image => Ok(crate::image::detect(path)),
        RegistrySource::Document => Ok(crate::document::detect(path)),
        _ => Ok(false),
    }
}

/// The file importer that recognizes `path` by its content, asked in registry order.
#[must_use]
pub fn recognized(path: &Path) -> Option<&'static str> {
    first_claimed(
        solstone_core_import::detect::ORDERED_FILE_IMPORTER_NAMES,
        |name| {
            RegistrySource::from_name(name)
                .is_some_and(|source| claims(source, path).unwrap_or(false))
        },
    )
}

/// Reserved registry seam; its real operation signature is defined by a later wave.
pub fn reserved_seam() -> Result<(), ImportSourcesError> {
    Err(ImportSourcesError::Unimplemented { module: "registry" })
}
