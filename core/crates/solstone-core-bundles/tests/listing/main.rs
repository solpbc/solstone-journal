// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a bundle's list says, against files whose contents are known.
//!
//! The files in `fixtures/` were made by other programs, so that a mistake
//! this crate shares with its own test code can't hide: GNU tar 1.35, Info-ZIP
//! 3.0, 7-Zip 26.04, gzip, bzip2, xz 5.4.5 and zstd 1.5.5. What made the ones in
//! `kinds.zip` is in `insides.rs`. Python only wrapped
//! the xz and zstd streams of `newer-methods.zip` in a zip.

mod formats;
mod hostile;
mod insides;
mod kit;
mod missing;
mod passwords;
#[cfg(unix)]
mod places;
mod resume;
mod source;
mod take;
mod workspace;
