// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

/// How far the readers go before they stop and say so.
///
/// There's no clock in here. Work is bounded by bytes and entries, so time is
/// too, and the same bundle gives the same list on any computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Containers inside containers. The next one down is `too_deep`.
    pub depth: usize,
    /// A container at the top may have this many bytes read and unpacked from
    /// it, everything inside it included, or `ratio` times its own size when
    /// that's more.
    pub top_bytes: u64,
    /// The same for one inside another. It's less, so that one bad container
    /// doesn't use up what the one around it may.
    pub nested_bytes: u64,
    /// The same for the whole bundle, to which each top-level container adds
    /// `ratio` times its size.
    pub bundle_bytes: u64,
    pub ratio: u64,
    /// Lines a container may add to the list, everything inside it included.
    pub top_entries: u64,
    pub nested_entries: u64,
    /// Scratch space in use at any moment.
    pub scratch: u64,
    /// A nested container smaller than this is unpacked in memory instead.
    pub in_memory: u64,
    /// Memory for one xz, lzma or zstd decoder.
    pub decoder_memory: u64,
    /// The same for a decoder running inside another. `xz -9` needs 65 MiB.
    pub inner_decoder_memory: u64,
    /// All of them together.
    pub all_decoder_memory: u64,
    /// Containers that are remembered, to tell when one turns up again. After
    /// that many, a repeat is opened like any other.
    pub remembered: usize,
}

impl Limits {
    pub fn with_scratch(scratch: u64) -> Self {
        Self {
            depth: 16,
            top_bytes: 64 * GIB,
            nested_bytes: 16 * GIB,
            bundle_bytes: 256 * GIB,
            ratio: 100,
            top_entries: 20_000_000,
            nested_entries: 5_000_000,
            scratch,
            in_memory: 8 * MIB,
            decoder_memory: 256 * MIB,
            inner_decoder_memory: 80 * MIB,
            all_decoder_memory: 512 * MIB,
            remembered: 1_000_000,
        }
    }
}

/// A name, link target or tar long name. Zip can't record a longer one.
pub(crate) const MAX_NAME: u64 = 64 * 1024;
/// One block of pax records.
pub(crate) const MAX_PAX: u64 = MIB;
