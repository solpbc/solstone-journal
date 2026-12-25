// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native, read-only screen-frame browser and extractor for `journal grab`.

mod encode;
mod error;
mod extract;
#[cfg(test)]
mod layout_tests;
mod payload;
mod reader;
mod render;
mod request;
mod selection;
mod time;

pub use error::{GrabFailure, GrabFailureClass};
pub use extract::{frame_at, frame_at_bounded};
pub use request::{GrabDiagnostics, GrabOutput, GrabRequest, RecordingDiagnostics};

#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub mod test_hooks {
    use std::path::Path;

    use crate::error::GrabFailure;
    use crate::extract;

    // rustc E0364/E0365: a public module cannot `pub use` `pub(crate)` items.
    // extract::decode_frames / extract::RgbFrame stay crate-private.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct RgbFrame {
        pub width: u32,
        pub height: u32,
        pub pixels: Vec<u8>,
    }

    pub fn decode_frames(path: &Path, ids: &[i64]) -> Result<Vec<Option<RgbFrame>>, GrabFailure> {
        Ok(extract::decode_frames(path, ids)?
            .into_iter()
            .map(|frame| {
                frame.map(|frame| RgbFrame {
                    width: frame.width,
                    height: frame.height,
                    pixels: frame.pixels,
                })
            })
            .collect())
    }
}

use std::path::Path;

/// Execute one fully-parsed grab request against `journal_root` using English copy.
pub fn run(
    journal_root: &Path,
    request: GrabRequest,
    diagnostics: &mut dyn GrabDiagnostics,
) -> Result<GrabOutput, GrabFailure> {
    run_in(
        solstone_core_cli_copy::ENGLISH,
        journal_root,
        request,
        diagnostics,
    )
}

/// Execute one fully-parsed grab request against `journal_root`, rendering
/// human output and errors in `locale` while keeping the JSON payload English.
pub fn run_in(
    locale: &str,
    journal_root: &Path,
    request: GrabRequest,
    diagnostics: &mut dyn GrabDiagnostics,
) -> Result<GrabOutput, GrabFailure> {
    payload::run_in(locale, journal_root, request, diagnostics)
}
