// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The text of a PDF, in the order its pages draw it.
//!
//! The file can come from anyone, and a small one can ask for a lot of work:
//! contents that unpack to gigabytes, forms that draw each other, or a broken
//! structure that has to be searched for again and again. So everything is
//! counted, and when a file has had its share, what was found by then is its
//! text. Nothing here goes deeper than a fixed number of levels.

mod collect;
mod font;
mod glyphs;
mod layout;
mod lexer;

use std::sync::Arc;

use hayro_syntax::{DecryptionError, LoadPdfError, Pdf, budget};

const MIB: usize = 1 << 20;

/// What was found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Text {
    pub text: String,
    /// There was more than a file gets.
    pub is_cut: bool,
    /// Some of it is damaged, or drawn with something that isn't there.
    pub has_gaps: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PdfError {
    /// It takes a password, or a way of unlocking that isn't known here.
    #[error("locked")]
    Locked,
    #[error("damaged")]
    Damaged,
}

/// How much memory a file this long can take beside itself. What its contents
/// unpack to counts until the end, and everything else while it's kept.
pub fn room_for(length: usize) -> usize {
    length
        .saturating_mul(64)
        .saturating_add(32 * MIB)
        .min(256 * MIB)
}

/// Finds its text, up to that many characters.
pub fn read(file: Arc<Vec<u8>>, longest: usize) -> Result<Text, PdfError> {
    // The parser counts for each thread.
    let work = file.len().saturating_mul(32).saturating_add(512 * MIB);
    budget::set(work, room_for(file.len()));
    let pdf = Pdf::new(file);
    let has_pages = pdf.as_ref().is_ok_and(|pdf| !pdf.pages().is_empty());
    if !has_pages && budget::is_spent() {
        // It took everything just to look for them.
        return Ok(Text {
            is_cut: true,
            ..Text::default()
        });
    }
    let pdf = pdf.map_err(|error| match error {
        LoadPdfError::Decryption(DecryptionError::InvalidEncryption) => PdfError::Damaged,
        LoadPdfError::Decryption(_) => PdfError::Locked,
        LoadPdfError::Invalid => PdfError::Damaged,
    })?;
    if !has_pages {
        return Err(PdfError::Damaged);
    }
    Ok(collect::text_of(&pdf, longest))
}

/// How much work with what was read a file still gets. One is about what it takes
/// to read one operand, or a third of a letter.
struct Steps(u64);

impl Steps {
    const ALL: u64 = 60_000_000;

    /// False once there are none left.
    fn take(&mut self, steps: u64) -> bool {
        self.0 = self.0.saturating_sub(steps);
        self.0 > 0
    }
}
